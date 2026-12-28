use crate::{RenderError, RenderTarget};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub target: RenderTarget,
    pub rgba8: Vec<u8>,
}

impl Frame {
    #[must_use = "a validated frame must be handled"]
    pub fn from_pixels(target: RenderTarget, rgba8: Vec<u8>) -> Result<Self, RenderError> {
        if target.size.width == 0 || target.size.height == 0 {
            return Err(RenderError::InvalidDisplayList(
                "target dimensions must be non-zero".to_owned(),
            ));
        }
        if rgba8.len() != target.size.pixel_count() * 4 {
            return Err(RenderError::InvalidDisplayList(format!(
                "expected {} bytes, got {}",
                target.size.pixel_count() * 4,
                rgba8.len()
            )));
        }
        Ok(Self { target, rgba8 })
    }

    #[must_use = "a transparent frame must be handled"]
    pub fn transparent(target: RenderTarget) -> Result<Self, RenderError> {
        Self::from_pixels(target, vec![0; target.size.pixel_count() * 4])
    }

    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.target.size.width || y >= self.target.size.height {
            return None;
        }
        let offset = (y as usize * self.target.size.width as usize + x as usize) * 4;
        Some([
            self.rgba8[offset],
            self.rgba8[offset + 1],
            self.rgba8[offset + 2],
            self.rgba8[offset + 3],
        ])
    }
}
