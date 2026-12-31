use std::num::NonZeroU64;
use std::sync::mpsc;

use rgui_graphics_core::{
    Affine2D, Clip, Color, DisplayList, DrawCommand, FillRect, Frame, Rect, RenderBackend,
    RenderError, StrokeRect,
};

const TARGET_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const UNIFORM_SIZE: u64 = 112;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct DrawUniforms {
    viewport: [f32; 4],
    rect: [f32; 4],
    color: [f32; 4],
    shape: [f32; 4],
    inv_x: [f32; 4],
    inv_y: [f32; 4],
    clip_meta: [u32; 4],
}

pub struct GpuRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    uniform_size: u64,
}

impl GpuRenderer {
    #[must_use = "returns a GPU renderer or an explicit unavailability error"]
    pub fn new() -> Result<Self, RenderError> {
        pollster::block_on(Self::initialize())
    }

    async fn initialize() -> Result<Self, RenderError> {
        let instance = wgpu::Instance::default();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: None,
            })
            .await
            .ok_or_else(|| map_no_adapter("request_adapter returned no adapter"))?;

        let info = adapter.get_info();
        validate_adapter_type(info.device_type, &info.name)?;

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("rgui-gpu-device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    memory_hints: wgpu::MemoryHints::default(),
                },
                None,
            )
            .await
            .map_err(map_device_error)?;

        let (bind_group_layout, pipeline) = create_pipeline(&device);

        Ok(Self {
            device,
            queue,
            pipeline,
            bind_group_layout,
            uniform_size: UNIFORM_SIZE,
        })
    }

    fn render_command(
        &mut self,
        render_pass: &mut wgpu::RenderPass<'_>,
        command: &DrawCommand,
        viewport: (u32, u32),
    ) {
        let prepared = match command {
            DrawCommand::FillRect(fill) => prepare_fill(fill, viewport),
            DrawCommand::StrokeRect(stroke) => prepare_stroke(stroke, viewport),
        };
        let Some(prepared) = prepared else {
            return;
        };

        let uniform_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rgui-gpu-uniform"),
            size: self.uniform_size,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let uniform = prepared.uniform;
        self.queue
            .write_buffer(&uniform_buffer, 0, bytemuck::bytes_of(&uniform));

        let storage_size = u64::from(prepared.half_planes.len().max(1) as u32) * 16;
        let storage_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rgui-gpu-clip-planes"),
            size: storage_size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if prepared.half_planes.is_empty() {
            self.queue.write_buffer(
                &storage_buffer,
                0,
                bytemuck::bytes_of(&[0.0_f32, 0.0, 0.0, 0.0]),
            );
        } else {
            self.queue.write_buffer(
                &storage_buffer,
                0,
                bytemuck::cast_slice(&prepared.half_planes),
            );
        }

        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rgui-gpu-bind-group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: storage_buffer.as_entire_binding(),
                },
            ],
        });

        render_pass.set_bind_group(0, &bind_group, &[]);
        render_pass.set_scissor_rect(
            prepared.scissor.x,
            prepared.scissor.y,
            prepared.scissor.width,
            prepared.scissor.height,
        );
        render_pass.draw(0..3, 0..1);
    }
}

impl RenderBackend for GpuRenderer {
    fn backend_name(&self) -> &'static str {
        "gpu-wgpu"
    }

    fn render(&mut self, display_list: &DisplayList) -> Result<Frame, RenderError> {
        let width = display_list.target.size.width;
        let height = display_list.target.size.height;
        if width == 0 || height == 0 {
            return Err(RenderError::InvalidDisplayList(
                "target dimensions must be non-zero".to_owned(),
            ));
        }

        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rgui-gpu-target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TARGET_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let texture_view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let clear = premultiplied_clear(display_list.clear);
        let color_attachment = Some(wgpu::RenderPassColorAttachment {
            view: &texture_view,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(clear),
                store: wgpu::StoreOp::Store,
            },
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("rgui-gpu-encoder"),
            });
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("rgui-gpu-render-pass"),
                color_attachments: std::slice::from_ref(&color_attachment),
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            render_pass.set_pipeline(&self.pipeline);
            for command in &display_list.commands {
                self.render_command(&mut render_pass, command, (width, height));
            }
        }

        let unpadded_bytes_per_row = width * 4;
        let alignment = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_bytes_per_row = unpadded_bytes_per_row.div_ceil(alignment) * alignment;
        let output_size = u64::from(padded_bytes_per_row) * u64::from(height);
        let output_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rgui-gpu-readback"),
            size: output_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &output_buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        self.queue.submit(Some(encoder.finish()));

        let buffer_slice = output_buffer.slice(..);
        let (sender, receiver) = mpsc::channel();
        buffer_slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        self.device.poll(wgpu::Maintain::Wait);
        receiver
            .recv()
            .map_err(|error| {
                RenderError::Backend(format!("GPU readback callback disconnected: {error}"))
            })?
            .map_err(|error| {
                RenderError::Backend(format!("GPU readback mapping failed: {error}"))
            })?;

        let mapped = buffer_slice.get_mapped_range();
        let row_bytes = unpadded_bytes_per_row as usize;
        let padded_row_bytes = padded_bytes_per_row as usize;
        let mut rgba8 = vec![0_u8; row_bytes * height as usize];
        for (row_index, row) in rgba8.chunks_exact_mut(row_bytes).enumerate() {
            let source_start = row_index * padded_row_bytes;
            row.copy_from_slice(&mapped[source_start..source_start + row_bytes]);
        }
        drop(mapped);
        output_buffer.unmap();

        Frame::from_pixels(display_list.target, rgba8)
    }
}

struct PreparedCommand {
    uniform: DrawUniforms,
    half_planes: Vec<[f32; 4]>,
    scissor: ScissorRect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ScissorRect {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

fn prepare_fill(fill: &FillRect, viewport: (u32, u32)) -> Option<PreparedCommand> {
    if !is_valid_rect(fill.rect) {
        return None;
    }
    let inverse = fill.affine.inverse()?;
    let half_planes = fill
        .clip
        .as_ref()
        .map_or_else(Vec::new, |clip| clip.polygon.half_planes());
    if fill.clip.is_some() && half_planes.is_empty() {
        return None;
    }
    let scissor = clip_pixel_bounds(fill.clip.as_ref(), viewport)?;
    Some(PreparedCommand {
        uniform: pack_uniform(
            viewport,
            fill.rect,
            fill.color,
            (fill.corner_radius, 0.0, 0.0),
            inverse,
            half_planes.len() as u32,
        ),
        half_planes,
        scissor,
    })
}

fn prepare_stroke(stroke: &StrokeRect, viewport: (u32, u32)) -> Option<PreparedCommand> {
    if !is_valid_rect(stroke.rect) || !stroke.stroke_width.is_finite() || stroke.stroke_width <= 0.0
    {
        return None;
    }
    let inverse = stroke.affine.inverse()?;
    let half_planes = stroke
        .clip
        .as_ref()
        .map_or_else(Vec::new, |clip| clip.polygon.half_planes());
    if stroke.clip.is_some() && half_planes.is_empty() {
        return None;
    }
    let scissor = clip_pixel_bounds(stroke.clip.as_ref(), viewport)?;
    Some(PreparedCommand {
        uniform: pack_uniform(
            viewport,
            stroke.rect,
            stroke.color,
            (stroke.corner_radius, stroke.stroke_width, 1.0),
            inverse,
            half_planes.len() as u32,
        ),
        half_planes,
        scissor,
    })
}

fn pack_uniform(
    viewport: (u32, u32),
    rect: Rect,
    color: Color,
    shape: (f32, f32, f32),
    inverse: Affine2D,
    half_plane_count: u32,
) -> DrawUniforms {
    DrawUniforms {
        viewport: [viewport.0 as f32, viewport.1 as f32, 0.0, 0.0],
        rect: [rect.x, rect.y, rect.width, rect.height],
        color: [
            f32::from(color.r) / 255.0,
            f32::from(color.g) / 255.0,
            f32::from(color.b) / 255.0,
            f32::from(color.a) / 255.0,
        ],
        shape: [shape.0, shape.1, shape.2, 0.0],
        inv_x: [inverse.a, inverse.b, inverse.c, inverse.d],
        inv_y: [inverse.tx, inverse.ty, 0.0, 0.0],
        clip_meta: [half_plane_count, 0, 0, 0],
    }
}

fn is_valid_rect(rect: Rect) -> bool {
    rect.x.is_finite()
        && rect.y.is_finite()
        && rect.width.is_finite()
        && rect.height.is_finite()
        && rect.width > 0.0
        && rect.height > 0.0
        && rect.right().is_finite()
        && rect.bottom().is_finite()
}

fn clip_pixel_bounds(clip: Option<&Clip>, viewport: (u32, u32)) -> Option<ScissorRect> {
    let width = viewport.0 as f32;
    let height = viewport.1 as f32;
    let bounds = clip.map_or(Rect::new(0.0, 0.0, width, height), |clip| {
        clip.conservative_rect()
    });
    let x0 = bounds.x.floor().max(0.0);
    let y0 = bounds.y.floor().max(0.0);
    let x1 = bounds.right().ceil().min(width);
    let y1 = bounds.bottom().ceil().min(height);
    if x0 >= x1 || y0 >= y1 {
        return None;
    }

    let x = x0 as u32;
    let y = y0 as u32;
    let x1 = x1 as u32;
    let y1 = y1 as u32;
    Some(ScissorRect {
        x,
        y,
        width: x1 - x,
        height: y1 - y,
    })
}

fn premultiplied_clear(color: Color) -> wgpu::Color {
    let alpha = f32::from(color.a) / 255.0;
    let red = (f32::from(color.r) * alpha).round().clamp(0.0, 255.0) as u8;
    let green = (f32::from(color.g) * alpha).round().clamp(0.0, 255.0) as u8;
    let blue = (f32::from(color.b) * alpha).round().clamp(0.0, 255.0) as u8;
    wgpu::Color {
        r: f64::from(red) / 255.0,
        g: f64::from(green) / 255.0,
        b: f64::from(blue) / 255.0,
        a: f64::from(color.a) / 255.0,
    }
}

fn create_pipeline(device: &wgpu::Device) -> (wgpu::BindGroupLayout, wgpu::RenderPipeline) {
    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("rgui-gpu-bind-group-layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: NonZeroU64::new(UNIFORM_SIZE),
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: NonZeroU64::new(16),
                },
                count: None,
            },
        ],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("rgui-gpu-pipeline-layout"),
        bind_group_layouts: &[&bind_group_layout],
        push_constant_ranges: &[],
    });
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("rgui-gpu-shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
    });
    let blend_component = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    };
    let target = Some(wgpu::ColorTargetState {
        format: TARGET_FORMAT,
        blend: Some(wgpu::BlendState {
            color: blend_component,
            alpha: blend_component,
        }),
        write_mask: wgpu::ColorWrites::ALL,
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("rgui-gpu-pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: std::slice::from_ref(&target),
        }),
        multiview: None,
        cache: None,
    });
    (bind_group_layout, pipeline)
}

fn map_no_adapter(reason: &str) -> RenderError {
    RenderError::GpuUnavailable(format!("no hardware GPU adapter available: {reason}"))
}

fn validate_adapter_type(device_type: wgpu::DeviceType, name: &str) -> Result<(), RenderError> {
    if device_type == wgpu::DeviceType::Cpu {
        return Err(RenderError::GpuUnavailable(format!(
            "software adapter '{name}' is not permitted; a hardware GPU is required"
        )));
    }
    Ok(())
}

fn map_device_error(error: wgpu::RequestDeviceError) -> RenderError {
    RenderError::GpuUnavailable(format!("failed to create GPU device: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rgui_graphics_core::{Affine2D, ConvexPolygon};

    #[test]
    fn missing_adapter_maps_to_gpu_unavailable() {
        let error = map_no_adapter("no suitable adapter");
        assert!(
            matches!(error, RenderError::GpuUnavailable(reason) if reason.contains("no suitable adapter"))
        );
    }

    #[test]
    fn software_adapter_is_rejected_as_gpu_unavailable() {
        let error = validate_adapter_type(wgpu::DeviceType::Cpu, "SwiftShader")
            .expect_err("CPU adapter must be rejected");
        assert!(
            matches!(error, RenderError::GpuUnavailable(reason) if reason.contains("SwiftShader"))
        );
    }

    #[test]
    fn hardware_adapter_type_is_accepted() {
        assert!(validate_adapter_type(wgpu::DeviceType::IntegratedGpu, "Apple GPU").is_ok());
        assert!(validate_adapter_type(wgpu::DeviceType::DiscreteGpu, "Discrete GPU").is_ok());
    }

    #[test]
    fn prepare_fill_packs_seven_vec4_words_inverse_and_exact_half_planes() {
        let polygon = ConvexPolygon::from_rect(Rect::new(2.0, 3.0, 8.0, 6.0));
        let clip = Clip::from_polygon(polygon.bounds(), polygon);
        let fill = FillRect {
            rect: Rect::new(0.0, 0.0, 10.0, 10.0),
            color: Color::rgb(255, 0, 0),
            corner_radius: 2.0,
            clip: Some(clip),
            affine: Affine2D::rotation_degrees(45.0),
        };
        let prepared = prepare_fill(&fill, (64, 48)).expect("invertible fill must prepare");
        let inverse = fill.affine.inverse().unwrap();
        assert_eq!(std::mem::size_of::<DrawUniforms>(), 112);
        assert_eq!(prepared.uniform.viewport, [64.0, 48.0, 0.0, 0.0]);
        assert_eq!(
            prepared.uniform.inv_x,
            [inverse.a, inverse.b, inverse.c, inverse.d]
        );
        assert_eq!(prepared.uniform.inv_y, [inverse.tx, inverse.ty, 0.0, 0.0]);
        assert_eq!(prepared.uniform.clip_meta, [4, 0, 0, 0]);
        assert_eq!(prepared.half_planes.len(), 4);
        assert!(prepared.half_planes.iter().all(|plane| plane[3] == 0.0));
    }

    #[test]
    fn prepare_fill_without_clip_uses_zero_planes_and_singular_affine_is_skipped() {
        let fill = FillRect {
            rect: Rect::new(0.0, 0.0, 10.0, 10.0),
            color: Color::rgb(0, 255, 0),
            corner_radius: 0.0,
            clip: None,
            affine: Affine2D::IDENTITY,
        };
        let prepared = prepare_fill(&fill, (16, 16)).expect("identity fill must prepare");
        assert_eq!(prepared.uniform.clip_meta, [0, 0, 0, 0]);
        assert!(prepared.half_planes.is_empty());

        let singular = FillRect {
            rect: Rect::new(0.0, 0.0, 10.0, 10.0),
            color: Color::rgb(255, 0, 0),
            corner_radius: 0.0,
            clip: None,
            affine: Affine2D::scaling(0.0, 1.0),
        };
        assert!(prepare_fill(&singular, (16, 16)).is_none());
    }

    #[test]
    fn prepare_fill_rejects_invalid_rect_bounds() {
        let invalid = FillRect {
            rect: Rect::new(f32::NAN, 0.0, 10.0, 10.0),
            color: Color::rgb(255, 0, 0),
            corner_radius: 0.0,
            clip: None,
            affine: Affine2D::IDENTITY,
        };
        assert!(prepare_fill(&invalid, (16, 16)).is_none());
    }
}
