use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    GpuUnavailable(String),
    InvalidDisplayList(String),
    Backend(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GpuUnavailable(reason) => write!(formatter, "GPU unavailable: {reason}"),
            Self::InvalidDisplayList(reason) => {
                write!(formatter, "invalid display list: {reason}")
            }
            Self::Backend(reason) => write!(formatter, "render backend error: {reason}"),
        }
    }
}

impl std::error::Error for RenderError {}
