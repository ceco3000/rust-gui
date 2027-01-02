use crate::{ErrorCategory, WindowError};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogicalSize {
    pub width: f64,
    pub height: f64,
}

impl LogicalSize {
    #[must_use]
    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    #[must_use]
    pub const fn zero() -> Self {
        Self::new(0.0, 0.0)
    }

    pub fn validate_initial(self) -> Result<(), WindowError> {
        if self.width.is_finite()
            && self.height.is_finite()
            && self.width > 0.0
            && self.height > 0.0
        {
            Ok(())
        } else {
            Err(WindowError::new(
                ErrorCategory::InvalidConfiguration,
                format!(
                    "initial logical size must be finite and positive, got {}x{}",
                    self.width, self.height
                ),
            ))
        }
    }

    pub fn validate_nonnegative(self) -> Result<(), WindowError> {
        if self.width.is_finite()
            && self.height.is_finite()
            && self.width >= 0.0
            && self.height >= 0.0
        {
            Ok(())
        } else {
            Err(WindowError::new(
                ErrorCategory::InvalidConfiguration,
                format!(
                    "logical size must be finite and non-negative, got {}x{}",
                    self.width, self.height
                ),
            ))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PhysicalSize {
    pub width: u32,
    pub height: u32,
}

impl PhysicalSize {
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.width == 0 || self.height == 0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MetricSnapshot {
    pub physical: PhysicalSize,
    pub logical: LogicalSize,
    pub scale_factor: f64,
}

impl MetricSnapshot {
    pub fn from_physical_and_scale(
        physical: PhysicalSize,
        scale_factor: f64,
    ) -> Result<Self, WindowError> {
        validate_scale_factor(scale_factor)?;
        let logical_width = f64::from(physical.width) / scale_factor;
        let logical_height = f64::from(physical.height) / scale_factor;
        let logical = LogicalSize::new(logical_width, logical_height);
        if !logical.width.is_finite() || !logical.height.is_finite() {
            return Err(WindowError::new(
                ErrorCategory::InvalidConfiguration,
                format!(
                    "physical size {}x{} with scale factor {scale_factor} produces an unrepresentable logical size",
                    physical.width, physical.height
                ),
            ));
        }
        Ok(Self {
            physical,
            logical,
            scale_factor,
        })
    }

    pub fn from_logical_and_scale(
        logical: LogicalSize,
        scale_factor: f64,
    ) -> Result<Self, WindowError> {
        logical.validate_nonnegative()?;
        validate_scale_factor(scale_factor)?;
        let physical_width = logical.width * scale_factor;
        let physical_height = logical.height * scale_factor;
        if !physical_width.is_finite()
            || !physical_height.is_finite()
            || physical_width > f64::from(u32::MAX)
            || physical_height > f64::from(u32::MAX)
        {
            return Err(WindowError::new(
                ErrorCategory::InvalidConfiguration,
                format!(
                    "logical size {}x{} with scale factor {scale_factor} cannot be represented as physical pixels",
                    logical.width, logical.height
                ),
            ));
        }
        let physical = PhysicalSize::new(
            (physical_width.round()).max(0.0) as u32,
            (physical_height.round()).max(0.0) as u32,
        );
        Self::from_physical_and_scale(physical, scale_factor)
    }

    pub fn validate(&self) -> Result<(), WindowError> {
        validate_scale_factor(self.scale_factor)?;
        let expected = Self::from_physical_and_scale(self.physical, self.scale_factor)?;
        if self.logical.width.is_finite()
            && self.logical.height.is_finite()
            && self.logical.width >= 0.0
            && self.logical.height >= 0.0
            && (self.logical.width - expected.logical.width).abs() <= f64::EPSILON * 8.0
            && (self.logical.height - expected.logical.height).abs() <= f64::EPSILON * 8.0
        {
            Ok(())
        } else {
            Err(WindowError::new(
                ErrorCategory::InvalidConfiguration,
                format!(
                    "metric snapshot logical size {}x{} does not match physical {}x{} and scale {}",
                    self.logical.width,
                    self.logical.height,
                    self.physical.width,
                    self.physical.height,
                    self.scale_factor
                ),
            ))
        }
    }

    pub fn with_physical_size(&self, physical: PhysicalSize) -> Result<Self, WindowError> {
        Self::from_physical_and_scale(physical, self.scale_factor)
    }

    pub fn with_scale_factor(&self, scale_factor: f64) -> Result<Self, WindowError> {
        Self::from_physical_and_scale(self.physical, scale_factor)
    }

    pub fn with_physical_and_scale(
        &self,
        physical: PhysicalSize,
        scale_factor: f64,
    ) -> Result<Self, WindowError> {
        Self::from_physical_and_scale(physical, scale_factor)
    }

    #[must_use]
    pub const fn logical_width(&self) -> f64 {
        self.logical.width
    }

    #[must_use]
    pub const fn logical_height(&self) -> f64 {
        self.logical.height
    }
}

pub fn validate_scale_factor(scale_factor: f64) -> Result<(), WindowError> {
    if scale_factor.is_finite() && scale_factor > 0.0 {
        Ok(())
    } else {
        Err(WindowError::new(
            ErrorCategory::InvalidConfiguration,
            format!("scale factor must be finite and greater than zero, got {scale_factor}"),
        ))
    }
}
