use rgui_graphics_core::{
    Clip, Color, DisplayList, DrawCommand, FillRect, Frame, Point, Rect, RenderBackend,
    RenderError, StrokeRect,
};

const HALF_PLANE_EPSILON: f32 = 1e-4;

#[derive(Debug, Clone, Copy, Default)]
pub struct CpuRenderer;

impl CpuRenderer {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl RenderBackend for CpuRenderer {
    fn backend_name(&self) -> &'static str {
        "cpu-software"
    }

    fn render(&mut self, display_list: &DisplayList) -> Result<Frame, RenderError> {
        let width = display_list.target.size.width;
        let height = display_list.target.size.height;
        if width == 0 || height == 0 {
            return Err(RenderError::InvalidDisplayList(
                "target dimensions must be non-zero".to_owned(),
            ));
        }

        let mut frame = Frame::transparent(display_list.target)?;
        let clear = premultiply(display_list.clear);
        for pixel in frame.rgba8.chunks_exact_mut(4) {
            pixel.copy_from_slice(&clear);
        }

        for command in &display_list.commands {
            match command {
                DrawCommand::FillRect(fill) => paint_fill(&mut frame, width, height, fill),
                DrawCommand::StrokeRect(stroke) => {
                    paint_stroke(&mut frame, width, height, stroke);
                }
            }
        }

        Ok(frame)
    }
}

fn paint_fill(frame: &mut Frame, width: u32, height: u32, fill: &FillRect) {
    if !is_valid_rect(fill.rect) {
        return;
    }
    let Some(inverse) = fill.affine.inverse() else {
        return;
    };
    let Some((x0, y0, x1, y1)) = clip_pixel_bounds(fill.clip.as_ref(), width, height) else {
        return;
    };
    let half_planes = fill
        .clip
        .as_ref()
        .map_or_else(Vec::new, |clip| clip.polygon.half_planes());
    if fill.clip.is_some() && half_planes.is_empty() {
        return;
    }

    for y in y0..y1 {
        for x in x0..x1 {
            let center_x = x as f32 + 0.5;
            let center_y = y as f32 + 0.5;
            if !inside_half_planes(center_x, center_y, &half_planes) {
                continue;
            }
            let Some(local) = inverse.map_point(Point::new(center_x, center_y)) else {
                continue;
            };
            let coverage = rounded_box_coverage(local.x, local.y, fill.rect, fill.corner_radius);
            blend_at(frame, width, x, y, fill.color, coverage);
        }
    }
}

fn paint_stroke(frame: &mut Frame, width: u32, height: u32, stroke: &StrokeRect) {
    if !is_valid_rect(stroke.rect) || !stroke.stroke_width.is_finite() || stroke.stroke_width <= 0.0
    {
        return;
    }
    let Some(inverse) = stroke.affine.inverse() else {
        return;
    };
    let Some((x0, y0, x1, y1)) = clip_pixel_bounds(stroke.clip.as_ref(), width, height) else {
        return;
    };
    let half_planes = stroke
        .clip
        .as_ref()
        .map_or_else(Vec::new, |clip| clip.polygon.half_planes());
    if stroke.clip.is_some() && half_planes.is_empty() {
        return;
    }
    let inner = Rect::new(
        stroke.rect.x + stroke.stroke_width,
        stroke.rect.y + stroke.stroke_width,
        stroke.rect.width - stroke.stroke_width * 2.0,
        stroke.rect.height - stroke.stroke_width * 2.0,
    );
    let inner_radius = (stroke.corner_radius - stroke.stroke_width).max(0.0);

    for y in y0..y1 {
        for x in x0..x1 {
            let center_x = x as f32 + 0.5;
            let center_y = y as f32 + 0.5;
            if !inside_half_planes(center_x, center_y, &half_planes) {
                continue;
            }
            let Some(local) = inverse.map_point(Point::new(center_x, center_y)) else {
                continue;
            };
            let outer = rounded_box_coverage(local.x, local.y, stroke.rect, stroke.corner_radius);
            let interior = rounded_box_coverage(local.x, local.y, inner, inner_radius);
            let coverage = outer * (1.0 - interior);
            blend_at(frame, width, x, y, stroke.color, coverage);
        }
    }
}

fn inside_half_planes(x: f32, y: f32, half_planes: &[[f32; 4]]) -> bool {
    half_planes
        .iter()
        .all(|plane| plane[0] * x + plane[1] * y <= plane[2] + HALF_PLANE_EPSILON)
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

fn rounded_box_coverage(px: f32, py: f32, rect: Rect, radius: f32) -> f32 {
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return 0.0;
    }
    let half = (rect.width * 0.5, rect.height * 0.5);
    let center = (rect.x + half.0, rect.y + half.1);
    let radius = radius.max(0.0).min(half.0).min(half.1);
    let qx = (px - center.0).abs() - (half.0 - radius);
    let qy = (py - center.1).abs() - (half.1 - radius);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let signed_distance = qx.max(qy).min(0.0) + outside - radius;
    (0.5 - signed_distance).clamp(0.0, 1.0)
}

fn clip_pixel_bounds(clip: Option<&Clip>, width: u32, height: u32) -> Option<(u32, u32, u32, u32)> {
    let bounds = clip.map_or(Rect::new(0.0, 0.0, width as f32, height as f32), |clip| {
        clip.conservative_rect()
    });
    let x0 = bounds.x.floor().max(0.0);
    let y0 = bounds.y.floor().max(0.0);
    let x1 = bounds.right().ceil().min(width as f32);
    let y1 = bounds.bottom().ceil().min(height as f32);
    if x0 >= x1 || y0 >= y1 {
        return None;
    }
    Some((x0 as u32, y0 as u32, x1 as u32, y1 as u32))
}

fn premultiply(color: Color) -> [u8; 4] {
    let alpha = f32::from(color.a) / 255.0;
    [
        to_u8(f32::from(color.r) * alpha),
        to_u8(f32::from(color.g) * alpha),
        to_u8(f32::from(color.b) * alpha),
        color.a,
    ]
}

fn blend_at(frame: &mut Frame, width: u32, x: u32, y: u32, color: Color, coverage: f32) {
    if coverage <= 0.0 {
        return;
    }
    let offset = (y as usize * width as usize + x as usize) * 4;
    let pixel = &mut frame.rgba8[offset..offset + 4];
    let src_alpha = f32::from(color.a) / 255.0 * coverage;
    let inverse_alpha = 1.0 - src_alpha;
    pixel[0] = to_u8(f32::from(color.r) * src_alpha + f32::from(pixel[0]) * inverse_alpha);
    pixel[1] = to_u8(f32::from(color.g) * src_alpha + f32::from(pixel[1]) * inverse_alpha);
    pixel[2] = to_u8(f32::from(color.b) * src_alpha + f32::from(pixel[2]) * inverse_alpha);
    pixel[3] = to_u8(255.0 * src_alpha + f32::from(pixel[3]) * inverse_alpha);
}

fn to_u8(value: f32) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}
