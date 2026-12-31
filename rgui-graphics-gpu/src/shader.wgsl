struct DrawUniforms {
    viewport: vec4<f32>,
    rect: vec4<f32>,
    color: vec4<f32>,
    shape: vec4<f32>,
    inv_x: vec4<f32>,
    inv_y: vec4<f32>,
    clip_meta: vec4<u32>,
}

@group(0) @binding(0) var<uniform> draw: DrawUniforms;
@group(0) @binding(1) var<storage, read> clip_planes: array<vec4<f32>>;

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4<f32> {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let position = positions[vertex_index];
    return vec4<f32>(position, 0.0, 1.0);
}

fn rounded_box_coverage(p: vec2<f32>, rect: vec4<f32>, radius_in: f32) -> f32 {
    if (rect.z <= 0.0 || rect.w <= 0.0) { return 0.0; }
    let half_size = rect.zw * 0.5;
    let center = rect.xy + half_size;
    let radius = clamp(radius_in, 0.0, min(half_size.x, half_size.y));
    let q = abs(p - center) - (half_size - vec2<f32>(radius));
    let outside = length(max(q, vec2<f32>(0.0)));
    let signed_distance = min(max(q.x, q.y), 0.0) + outside - radius;
    return clamp(0.5 - signed_distance, 0.0, 1.0);
}

@fragment
fn fs_main(@builtin(position) fragment_position: vec4<f32>) -> @location(0) vec4<f32> {
    let p = fragment_position.xy;
    let plane_count = draw.clip_meta.x;
    for (var i: u32 = 0u; i < plane_count; i = i + 1u) {
        let plane = clip_planes[i];
        if (plane.x * p.x + plane.y * p.y > plane.z + 1e-4) {
            discard;
        }
    }

    let local = vec2<f32>(
        draw.inv_x.x * p.x + draw.inv_x.z * p.y + draw.inv_y.x,
        draw.inv_x.y * p.x + draw.inv_x.w * p.y + draw.inv_y.y,
    );
    let radius = draw.shape.x;
    let stroke_width = draw.shape.y;
    let is_stroke = draw.shape.z > 0.5;
    var coverage = rounded_box_coverage(local, draw.rect, radius);

    if (is_stroke) {
        if (stroke_width <= 0.0) {
            coverage = 0.0;
        } else {
            let inner = vec4<f32>(
                draw.rect.x + stroke_width,
                draw.rect.y + stroke_width,
                draw.rect.z - stroke_width * 2.0,
                draw.rect.w - stroke_width * 2.0,
            );
            let inner_radius = max(radius - stroke_width, 0.0);
            let interior = rounded_box_coverage(local, inner, inner_radius);
            coverage = coverage * (1.0 - interior);
        }
    }

    let alpha = draw.color.a * coverage;
    return vec4<f32>(draw.color.rgb * alpha, alpha);
}
