use crate::{Affine2D, Clip, Color, Rect, RenderTarget};

#[derive(Debug, Clone, PartialEq)]
pub struct FillRect {
    pub rect: Rect,
    pub affine: Affine2D,
    pub color: Color,
    pub corner_radius: f32,
    pub clip: Option<Clip>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StrokeRect {
    pub rect: Rect,
    pub affine: Affine2D,
    pub color: Color,
    pub stroke_width: f32,
    pub corner_radius: f32,
    pub clip: Option<Clip>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DrawCommand {
    FillRect(FillRect),
    StrokeRect(StrokeRect),
}

#[derive(Debug, Clone, PartialEq)]
pub struct DisplayList {
    pub target: RenderTarget,
    pub clear: Color,
    pub commands: Vec<DrawCommand>,
}

impl DisplayList {
    #[must_use]
    pub fn new(target: RenderTarget, clear: Color) -> Self {
        Self {
            target,
            clear,
            commands: Vec::new(),
        }
    }

    pub fn set_clear(&mut self, clear: Color) {
        self.clear = clear;
    }

    pub fn fill_rect(&mut self, rect: Rect, color: Color, corner_radius: f32, clip: Option<Clip>) {
        self.fill_rect_with_affine(rect, color, corner_radius, clip, Affine2D::IDENTITY);
    }

    pub fn fill_rect_with_affine(
        &mut self,
        rect: Rect,
        color: Color,
        corner_radius: f32,
        clip: Option<Clip>,
        affine: Affine2D,
    ) {
        self.commands.push(DrawCommand::FillRect(FillRect {
            rect,
            affine,
            color,
            corner_radius,
            clip,
        }));
    }

    pub fn stroke_rect(
        &mut self,
        rect: Rect,
        color: Color,
        stroke_width: f32,
        corner_radius: f32,
        clip: Option<Clip>,
    ) {
        self.stroke_rect_with_affine(
            rect,
            color,
            stroke_width,
            corner_radius,
            clip,
            Affine2D::IDENTITY,
        );
    }

    pub fn stroke_rect_with_affine(
        &mut self,
        rect: Rect,
        color: Color,
        stroke_width: f32,
        corner_radius: f32,
        clip: Option<Clip>,
        affine: Affine2D,
    ) {
        self.commands.push(DrawCommand::StrokeRect(StrokeRect {
            rect,
            affine,
            color,
            stroke_width,
            corner_radius,
            clip,
        }));
    }
}
