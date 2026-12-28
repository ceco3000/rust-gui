struct DrawUniforms {
    viewport: vec4<f32>,
    rect: vec4<f32>,
    color: vec4<f32>,
    shape: vec4<f32>,
    clip: vec4<f32>,
}

@group(0) @binding(0) var<uniform> draw: DrawUniforms;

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
    if (p.x < draw.clip.x || p.y < draw.clip.y || p.x >= draw.clip.z || p.y >= draw.clip.w) {
        discard;
    }

    let radius = draw.shape.x;
    let stroke_width = draw.shape.y;
    let is_stroke = draw.shape.z > 0.5;
    var coverage = rounded_box_coverage(p, draw.rect, radius);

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
            let interior = rounded_box_coverage(p, inner, inner_radius);
            coverage = coverage * (1.0 - interior);
        }
    }

    let alpha = draw.color.a * coverage;
    return vec4<f32>(draw.color.rgb * alpha, alpha);
}
