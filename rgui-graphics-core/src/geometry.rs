#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Size {
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    #[must_use]
    pub const fn pixel_count(self) -> usize {
        self.width as usize * self.height as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderTarget {
    pub size: Size,
}

impl RenderTarget {
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self {
        Self {
            size: Size::new(width, height),
        }
    }

    #[must_use]
    pub const fn size(self) -> Size {
        self.size
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    #[must_use]
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    #[must_use]
    pub fn right(self) -> f32 {
        self.x + self.width
    }

    #[must_use]
    pub fn bottom(self) -> f32 {
        self.y + self.height
    }

    #[must_use]
    pub fn contains(self, point: Point) -> bool {
        if !point.is_finite() || !has_positive_finite_bounds(self) {
            return false;
        }
        point.x >= self.x && point.x < self.right() && point.y >= self.y && point.y < self.bottom()
    }

    #[must_use]
    pub fn intersection(self, other: Self) -> Option<Self> {
        if !has_positive_finite_bounds(self) || !has_positive_finite_bounds(other) {
            return None;
        }
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = self.right().min(other.right());
        let bottom = self.bottom().min(other.bottom());
        if right > left && bottom > top {
            Some(Self::new(left, top, right - left, bottom - top))
        } else {
            None
        }
    }

    #[must_use]
    pub fn intersects(self, other: Self) -> bool {
        self.intersection(other).is_some()
    }
}

const SINGULAR_REL_EPSILON: f64 = f32::EPSILON as f64;
const POLYGON_REL_EPSILON: f64 = 1e-7;
const MAX_AFFINE_COMPONENT: f64 = (f32::MAX / 4.0) as f64;

fn normalize_zero(value: f32) -> f32 {
    if value == 0.0 {
        0.0
    } else {
        value
    }
}

fn finite_component(value: f32, default: f32) -> f32 {
    if value.is_finite() {
        normalize_zero(value.clamp(-MAX_AFFINE_COMPONENT as f32, MAX_AFFINE_COMPONENT as f32))
    } else {
        default
    }
}

fn clamp_f64(value: f64, limit: f64) -> Option<f32> {
    if !value.is_finite() {
        return None;
    }
    let clamped = value.clamp(-limit, limit);
    let converted = clamped as f32;
    converted.is_finite().then_some(normalize_zero(converted))
}

fn checked_f64_to_f32(value: f64) -> Option<f32> {
    if !value.is_finite() || value > f64::from(f32::MAX) || value < f64::from(f32::MIN) {
        return None;
    }
    Some(normalize_zero(value as f32))
}

fn skew_component(degrees: f32) -> f32 {
    if !degrees.is_finite() {
        return 0.0;
    }
    let remaining = f64::from(degrees).rem_euclid(180.0);
    let tangent = match remaining {
        0.0 => 0.0,
        45.0 => 1.0,
        90.0 => MAX_AFFINE_COMPONENT,
        135.0 => -1.0,
        value => value.to_radians().tan(),
    };
    clamp_f64(tangent, MAX_AFFINE_COMPONENT).unwrap_or(0.0)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine2D {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub tx: f32,
    pub ty: f32,
}

impl Affine2D {
    pub const IDENTITY: Self = Self {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };

    #[must_use]
    pub fn translation(x: f32, y: f32) -> Self {
        Self {
            tx: finite_component(x, 0.0),
            ty: finite_component(y, 0.0),
            ..Self::IDENTITY
        }
    }

    #[must_use]
    pub fn scaling(x: f32, y: f32) -> Self {
        Self {
            a: finite_component(x, 1.0),
            d: finite_component(y, 1.0),
            ..Self::IDENTITY
        }
    }

    #[must_use]
    pub fn rotation_degrees(degrees: f32) -> Self {
        if !degrees.is_finite() {
            return Self::IDENTITY;
        }
        let rem = f64::from(degrees).rem_euclid(360.0);
        let normalized = if rem > 180.0 { rem - 360.0 } else { rem };
        let (sin, cos) = match normalized {
            value if value == 0.0 || value == 360.0 => (0.0, 1.0),
            90.0 => (1.0, 0.0),
            -90.0 => (-1.0, 0.0),
            value if value == 180.0 || value == -180.0 => (0.0, -1.0),
            value => value.to_radians().sin_cos(),
        };
        Self {
            a: clamp_f64(cos, MAX_AFFINE_COMPONENT).unwrap_or(1.0),
            b: clamp_f64(sin, MAX_AFFINE_COMPONENT).unwrap_or(0.0),
            c: clamp_f64(-sin, MAX_AFFINE_COMPONENT).unwrap_or(0.0),
            d: clamp_f64(cos, MAX_AFFINE_COMPONENT).unwrap_or(1.0),
            tx: 0.0,
            ty: 0.0,
        }
    }

    #[must_use]
    pub fn skew_degrees(x_degrees: f32, y_degrees: f32) -> Self {
        Self {
            a: 1.0,
            b: skew_component(y_degrees),
            c: skew_component(x_degrees),
            d: 1.0,
            tx: 0.0,
            ty: 0.0,
        }
    }

    fn is_finite(self) -> bool {
        self.a.is_finite()
            && self.b.is_finite()
            && self.c.is_finite()
            && self.d.is_finite()
            && self.tx.is_finite()
            && self.ty.is_finite()
    }

    #[must_use]
    pub fn map_point(self, point: Point) -> Option<Point> {
        if !self.is_finite() || !point.is_finite() {
            return None;
        }
        let a = f64::from(self.a);
        let b = f64::from(self.b);
        let c = f64::from(self.c);
        let d = f64::from(self.d);
        let tx = f64::from(self.tx);
        let ty = f64::from(self.ty);
        let x = f64::from(point.x);
        let y = f64::from(point.y);
        Some(Point::new(
            checked_f64_to_f32(a * x + c * y + tx)?,
            checked_f64_to_f32(b * x + d * y + ty)?,
        ))
    }

    #[must_use]
    pub fn after(self, inner: Self) -> Self {
        if !self.is_finite() || !inner.is_finite() {
            return Self::IDENTITY;
        }
        let outer = [self.a, self.b, self.c, self.d, self.tx, self.ty].map(f64::from);
        let inner = [inner.a, inner.b, inner.c, inner.d, inner.tx, inner.ty].map(f64::from);
        let component =
            |value: f64, fallback: f32| clamp_f64(value, MAX_AFFINE_COMPONENT).unwrap_or(fallback);
        Self {
            a: component(outer[0] * inner[0] + outer[2] * inner[1], self.a),
            b: component(outer[1] * inner[0] + outer[3] * inner[1], self.b),
            c: component(outer[0] * inner[2] + outer[2] * inner[3], self.c),
            d: component(outer[1] * inner[2] + outer[3] * inner[3], self.d),
            tx: component(
                outer[0] * inner[4] + outer[2] * inner[5] + outer[4],
                self.tx,
            ),
            ty: component(
                outer[1] * inner[4] + outer[3] * inner[5] + outer[5],
                self.ty,
            ),
        }
    }

    #[must_use]
    pub fn inverse(self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }
        let a = f64::from(self.a);
        let b = f64::from(self.b);
        let c = f64::from(self.c);
        let d = f64::from(self.d);
        let tx = f64::from(self.tx);
        let ty = f64::from(self.ty);
        let determinant = a * d - b * c;
        let scale = a.abs().max(b.abs()).max(c.abs()).max(d.abs());
        if !determinant.is_finite()
            || scale == 0.0
            || determinant.abs() <= SINGULAR_REL_EPSILON * scale * scale.max(1.0)
        {
            return None;
        }
        let inverse_determinant = 1.0 / determinant;
        let values = [
            d * inverse_determinant,
            -b * inverse_determinant,
            -c * inverse_determinant,
            a * inverse_determinant,
            (c * ty - d * tx) * inverse_determinant,
            (b * tx - a * ty) * inverse_determinant,
        ];
        let converted = values
            .into_iter()
            .map(checked_f64_to_f32)
            .collect::<Option<Vec<_>>>()?;
        let [a, b, c, d, tx, ty] = converted.as_slice() else {
            return None;
        };
        Some(Self {
            a: *a,
            b: *b,
            c: *c,
            d: *d,
            tx: *tx,
            ty: *ty,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConvexPolygon {
    vertices: Vec<Point>,
}

impl ConvexPolygon {
    fn empty() -> Self {
        Self {
            vertices: Vec::new(),
        }
    }

    #[must_use]
    pub fn new(vertices: Vec<Point>) -> Self {
        if vertices.iter().any(|point| !point.is_finite()) {
            return Self::empty();
        }
        let normalized = vertices
            .into_iter()
            .map(|point| Point::new(normalize_zero(point.x), normalize_zero(point.y)))
            .collect::<Vec<_>>();
        let mut cleaned = Vec::with_capacity(normalized.len());
        for point in normalized {
            if cleaned.last().copied() != Some(point) {
                cleaned.push(point);
            }
        }
        if cleaned.len() > 1 && cleaned.first() == cleaned.last() {
            cleaned.pop();
        }
        if cleaned.len() < 3 {
            return Self::empty();
        }
        let signed_twice_area = signed_twice_area(&cleaned);
        if !signed_twice_area.is_finite() || signed_twice_area.abs() * 0.5 < 1e-12 {
            return Self::empty();
        }
        if signed_twice_area < 0.0 {
            cleaned.reverse();
        }
        if bounds_of_points(&cleaned).is_none()
            || !is_weakly_convex_ccw(&cleaned)
            || !is_simple_polygon(&cleaned)
        {
            return Self::empty();
        }
        let start = cleaned
            .iter()
            .enumerate()
            .min_by(|(_, left), (_, right)| {
                left.x
                    .total_cmp(&right.x)
                    .then_with(|| left.y.total_cmp(&right.y))
            })
            .map_or(0, |(index, _)| index);
        cleaned.rotate_left(start);
        Self { vertices: cleaned }
    }

    #[must_use]
    pub fn from_rect(rect: Rect) -> Self {
        if !has_positive_finite_bounds(rect) {
            return Self::empty();
        }
        let rect = Rect::new(
            normalize_zero(rect.x),
            normalize_zero(rect.y),
            normalize_zero(rect.width),
            normalize_zero(rect.height),
        );
        Self::new(vec![
            Point::new(rect.x, rect.y),
            Point::new(rect.right(), rect.y),
            Point::new(rect.right(), rect.bottom()),
            Point::new(rect.x, rect.bottom()),
        ])
    }

    #[must_use]
    pub fn vertices(&self) -> &[Point] {
        &self.vertices
    }

    #[must_use]
    pub fn bounds(&self) -> Rect {
        bounds_of_points(&self.vertices).unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0))
    }

    #[must_use]
    pub fn contains(&self, point: Point) -> bool {
        if self.vertices.len() < 3 || !point.is_finite() {
            return false;
        }
        self.vertices
            .iter()
            .zip(self.vertices.iter().cycle().skip(1))
            .take(self.vertices.len())
            .all(|(&start, &end)| edge_contains(start, end, point))
    }

    #[must_use]
    pub fn area(&self) -> f32 {
        if self.vertices.len() < 3 {
            return 0.0;
        }
        clamp_f64(
            signed_twice_area(&self.vertices).abs() * 0.5,
            MAX_AFFINE_COMPONENT,
        )
        .unwrap_or(0.0)
    }

    #[must_use]
    pub fn transformed(&self, affine: Affine2D) -> Self {
        if self.vertices.is_empty() {
            return Self::empty();
        }
        let transformed = self
            .vertices
            .iter()
            .map(|&point| affine.map_point(point))
            .collect::<Option<Vec<_>>>();
        transformed.map_or_else(Self::empty, Self::new)
    }

    #[must_use]
    pub fn intersection(&self, other: &Self) -> Self {
        if self.vertices.len() < 3 || other.vertices.len() < 3 {
            return Self::empty();
        }
        let clipped = other
            .vertices
            .iter()
            .zip(other.vertices.iter().cycle().skip(1))
            .take(other.vertices.len())
            .fold(self.vertices.clone(), |subject, (&start, &end)| {
                clip_polygon_against_edge(&subject, start, end)
            });
        Self::new(clipped)
    }

    #[must_use]
    pub fn half_planes(&self) -> Vec<[f32; 4]> {
        if self.vertices.len() < 3 {
            return Vec::new();
        }
        self.vertices
            .iter()
            .zip(self.vertices.iter().cycle().skip(1))
            .take(self.vertices.len())
            .filter_map(|(&start, &end)| half_plane(start, end))
            .collect()
    }
}

fn bounds_of_points(points: &[Point]) -> Option<Rect> {
    let Some((first, rest)) = points.split_first() else {
        return Some(Rect::new(0.0, 0.0, 0.0, 0.0));
    };
    if !first.is_finite() || rest.iter().any(|point| !point.is_finite()) {
        return None;
    }
    let (min_x, max_x, min_y, max_y) = rest.iter().fold(
        (
            f64::from(first.x),
            f64::from(first.x),
            f64::from(first.y),
            f64::from(first.y),
        ),
        |(min_x, max_x, min_y, max_y), point| {
            (
                min_x.min(f64::from(point.x)),
                max_x.max(f64::from(point.x)),
                min_y.min(f64::from(point.y)),
                max_y.max(f64::from(point.y)),
            )
        },
    );
    let x = normalize_zero(min_x as f32);
    let y = normalize_zero(min_y as f32);
    let max_x = normalize_zero(max_x as f32);
    let max_y = normalize_zero(max_y as f32);
    let width = conservative_span(x, max_x)?;
    let height = conservative_span(y, max_y)?;
    let bounds = Rect::new(x, y, width, height);
    (bounds.x.is_finite()
        && bounds.y.is_finite()
        && bounds.width.is_finite()
        && bounds.height.is_finite()
        && bounds.right().is_finite()
        && bounds.bottom().is_finite()
        && bounds.right() >= max_x
        && bounds.bottom() >= max_y)
        .then_some(bounds)
}

fn conservative_span(min: f32, max: f32) -> Option<f32> {
    if !min.is_finite() || !max.is_finite() || max < min {
        return None;
    }
    if max == min {
        return Some(0.0);
    }
    let rounded = (f64::from(max) - f64::from(min)) as f32;
    if !rounded.is_finite() || rounded <= 0.0 {
        return None;
    }
    let span = if min + rounded >= max {
        rounded
    } else {
        f32::from_bits(rounded.to_bits() + 1)
    };
    let end = min + span;
    (span.is_finite() && end.is_finite() && end >= max).then_some(span)
}

fn signed_twice_area(vertices: &[Point]) -> f64 {
    vertices
        .iter()
        .zip(vertices.iter().cycle().skip(1))
        .take(vertices.len())
        .map(|(&start, &end)| {
            f64::from(start.x) * f64::from(end.y) - f64::from(end.x) * f64::from(start.y)
        })
        .sum()
}

fn edge_cross_value(start: Point, end: Point, point: Point) -> f64 {
    let dx = f64::from(end.x) - f64::from(start.x);
    let dy = f64::from(end.y) - f64::from(start.y);
    dx * (f64::from(point.y) - f64::from(start.y)) - dy * (f64::from(point.x) - f64::from(start.x))
}

fn edge_tolerance(start: Point, end: Point, first: Point, second: Point) -> f64 {
    let dx = (f64::from(end.x) - f64::from(start.x)).abs();
    let dy = (f64::from(end.y) - f64::from(start.y)).abs();
    let edge_scale = dx.max(dy).max(1.0);
    let coordinate_scale = [
        start.x, start.y, end.x, end.y, first.x, first.y, second.x, second.y,
    ]
    .into_iter()
    .map(|value| f64::from(value).abs())
    .fold(1.0_f64, f64::max);
    edge_scale * coordinate_scale * POLYGON_REL_EPSILON
}

fn edge_contains(start: Point, end: Point, point: Point) -> bool {
    let tolerance = edge_tolerance(start, end, point, point);
    edge_cross_value(start, end, point) >= -tolerance
}

fn is_weakly_convex_ccw(vertices: &[Point]) -> bool {
    let count = vertices.len();
    (0..count).all(|index| {
        let previous = vertices[(index + count - 1) % count];
        let current = vertices[index];
        let next = vertices[(index + 1) % count];
        let cross = edge_cross_value(previous, current, next);
        cross >= -edge_tolerance(previous, current, next, next)
    })
}

fn is_simple_polygon(vertices: &[Point]) -> bool {
    let count = vertices.len();
    (0..count).all(|first| {
        ((first + 2)..count)
            .filter(|&second| !(first == 0 && second + 1 == count))
            .all(|second| {
                !segments_intersect(
                    vertices[first],
                    vertices[(first + 1) % count],
                    vertices[second],
                    vertices[(second + 1) % count],
                )
            })
    })
}

fn segments_intersect(
    first_start: Point,
    first_end: Point,
    second_start: Point,
    second_end: Point,
) -> bool {
    let second_start_cross = edge_cross_value(first_start, first_end, second_start);
    let second_end_cross = edge_cross_value(first_start, first_end, second_end);
    let first_start_cross = edge_cross_value(second_start, second_end, first_start);
    let first_end_cross = edge_cross_value(second_start, second_end, first_end);
    let first_tolerance = edge_tolerance(first_start, first_end, second_start, second_end);
    let second_tolerance = edge_tolerance(second_start, second_end, first_start, first_end);
    let straddles = |left: f64, right: f64, tolerance: f64| {
        (left > tolerance && right < -tolerance) || (left < -tolerance && right > tolerance)
    };
    straddles(second_start_cross, second_end_cross, first_tolerance)
        && straddles(first_start_cross, first_end_cross, second_tolerance)
        || point_on_segment(
            first_start,
            first_end,
            second_start,
            second_start_cross,
            first_tolerance,
        )
        || point_on_segment(
            first_start,
            first_end,
            second_end,
            second_end_cross,
            first_tolerance,
        )
        || point_on_segment(
            second_start,
            second_end,
            first_start,
            first_start_cross,
            second_tolerance,
        )
        || point_on_segment(
            second_start,
            second_end,
            first_end,
            first_end_cross,
            second_tolerance,
        )
}

fn point_on_segment(start: Point, end: Point, point: Point, cross: f64, tolerance: f64) -> bool {
    cross.abs() <= tolerance
        && point.x >= start.x.min(end.x)
        && point.x <= start.x.max(end.x)
        && point.y >= start.y.min(end.y)
        && point.y <= start.y.max(end.y)
}

fn line_intersection(
    first: Point,
    second: Point,
    first_value: f64,
    second_value: f64,
) -> Option<Point> {
    let denominator = first_value - second_value;
    if !denominator.is_finite() || denominator == 0.0 {
        return None;
    }
    let parameter = (first_value / denominator).clamp(0.0, 1.0);
    let x = f64::from(first.x) + parameter * (f64::from(second.x) - f64::from(first.x));
    let y = f64::from(first.y) + parameter * (f64::from(second.y) - f64::from(first.y));
    Some(Point::new(checked_f64_to_f32(x)?, checked_f64_to_f32(y)?))
}

fn clip_polygon_against_edge(subject: &[Point], start: Point, end: Point) -> Vec<Point> {
    let Some(&last) = subject.last() else {
        return Vec::new();
    };
    subject
        .iter()
        .copied()
        .fold(
            (last, Vec::with_capacity(subject.len() + 1)),
            |(previous, mut output), current| {
                let previous_value = edge_cross_value(start, end, previous);
                let current_value = edge_cross_value(start, end, current);
                let tolerance = edge_tolerance(start, end, previous, current);
                let previous_inside = previous_value >= -tolerance;
                let current_inside = current_value >= -tolerance;
                if previous_inside != current_inside {
                    if let Some(intersection) =
                        line_intersection(previous, current, previous_value, current_value)
                    {
                        output.push(intersection);
                    }
                }
                if current_inside {
                    output.push(current);
                }
                (current, output)
            },
        )
        .1
}

fn half_plane(start: Point, end: Point) -> Option<[f32; 4]> {
    let x0 = f64::from(start.x);
    let y0 = f64::from(start.y);
    let dx = f64::from(end.x) - x0;
    let dy = f64::from(end.y) - y0;
    let mut a = dy;
    let mut b = -dx;
    let mut c = dy * x0 - dx * y0;
    let scale = a.abs().max(b.abs()).max(c.abs());
    if !scale.is_finite() || scale == 0.0 {
        return None;
    }
    if scale > MAX_AFFINE_COMPONENT {
        let factor = MAX_AFFINE_COMPONENT / scale;
        a *= factor;
        b *= factor;
        c *= factor;
    }
    Some([
        clamp_f64(a, MAX_AFFINE_COMPONENT)?,
        clamp_f64(b, MAX_AFFINE_COMPONENT)?,
        clamp_f64(c, MAX_AFFINE_COMPONENT)?,
        0.0,
    ])
}

fn has_positive_finite_bounds(rect: Rect) -> bool {
    rect.x.is_finite()
        && rect.y.is_finite()
        && rect.width.is_finite()
        && rect.height.is_finite()
        && rect.width > 0.0
        && rect.height > 0.0
        && rect.right().is_finite()
        && rect.bottom().is_finite()
}

fn conservative_clip_rect(rect: Rect, polygon: &ConvexPolygon) -> Rect {
    if polygon.vertices.is_empty() {
        return if has_positive_finite_bounds(rect) {
            rect
        } else {
            Rect::new(0.0, 0.0, 0.0, 0.0)
        };
    }
    let bounds = polygon.bounds();
    let covers_bounds = has_positive_finite_bounds(rect)
        && rect.x <= bounds.x
        && rect.y <= bounds.y
        && rect.right() >= bounds.right()
        && rect.bottom() >= bounds.bottom();
    if covers_bounds {
        rect
    } else {
        bounds
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub rect: Rect,
    pub polygon: ConvexPolygon,
}

impl Clip {
    #[must_use]
    pub fn new(rect: Rect) -> Self {
        Self {
            rect,
            polygon: ConvexPolygon::from_rect(rect),
        }
    }

    #[must_use]
    pub fn from_polygon(rect: Rect, polygon: ConvexPolygon) -> Self {
        let rect = conservative_clip_rect(rect, &polygon);
        Self { rect, polygon }
    }

    #[must_use]
    pub fn conservative_rect(&self) -> Rect {
        conservative_clip_rect(self.rect, &self.polygon)
    }
}
