use crate::{
    AppResult,
    capture::geometry::{PhysicalRect, RgbaFrame},
};

pub trait CaptureBackend: Send + Sync {
    fn capture_region(&self, region: PhysicalRect) -> AppResult<RgbaFrame>;
}

#[cfg(target_os = "windows")]
pub fn platform_backend() -> Box<dyn CaptureBackend> {
    Box::new(super::windows_dxgi::WindowsDxgiBackend)
}

#[cfg(not(target_os = "windows"))]
pub fn platform_backend() -> Box<dyn CaptureBackend> {
    Box::new(UnsupportedBackend)
}

#[cfg(not(target_os = "windows"))]
struct UnsupportedBackend;

#[cfg(not(target_os = "windows"))]
impl CaptureBackend for UnsupportedBackend {
    fn capture_region(&self, _region: PhysicalRect) -> AppResult<RgbaFrame> {
        Err(crate::AppError::capture_unavailable(
            "Esta versão nativa oferece captura somente no Windows 11.",
        ))
    }
}
