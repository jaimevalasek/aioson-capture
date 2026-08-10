#![cfg(target_os = "windows")]

use aioson_capture_lib::capture::{
    backend::CaptureBackend, geometry::PhysicalRect, windows_dxgi::WindowsDxgiBackend,
};
use windows::{
    Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, DXGI_ERROR_NOT_FOUND, IDXGIFactory1, IDXGIOutput6,
    },
    core::{Interface, Result as WindowsResult},
};

fn wide_string(value: &[u16]) -> String {
    let end = value
        .iter()
        .position(|character| *character == 0)
        .unwrap_or(value.len());
    String::from_utf16_lossy(&value[..end])
}

fn print_outputs() -> WindowsResult<()> {
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1()? };
    let mut adapter_index = 0;
    loop {
        let adapter = match unsafe { factory.EnumAdapters1(adapter_index) } {
            Ok(adapter) => adapter,
            Err(error) if error.code() == DXGI_ERROR_NOT_FOUND => break,
            Err(error) => return Err(error),
        };
        let adapter_desc = unsafe { adapter.GetDesc1()? };
        println!(
            "adapter {adapter_index}: {} flags={:#x}",
            wide_string(&adapter_desc.Description),
            adapter_desc.Flags
        );
        let mut output_index = 0;
        loop {
            let output = match unsafe { adapter.EnumOutputs(output_index) } {
                Ok(output) => output,
                Err(error) if error.code() == DXGI_ERROR_NOT_FOUND => break,
                Err(error) => return Err(error),
            };
            let descriptor = unsafe { output.GetDesc()? };
            println!(
                "  output {output_index}: {} bounds=({}, {})-({}, {}) attached={} rotation={:?}",
                wide_string(&descriptor.DeviceName),
                descriptor.DesktopCoordinates.left,
                descriptor.DesktopCoordinates.top,
                descriptor.DesktopCoordinates.right,
                descriptor.DesktopCoordinates.bottom,
                descriptor.AttachedToDesktop.as_bool(),
                descriptor.Rotation
            );
            if let Ok(output6) = output.cast::<IDXGIOutput6>() {
                let descriptor1 = unsafe { output6.GetDesc1()? };
                println!(
                    "    color space={:?} bits-per-color={} luminance=({}, {}, {})",
                    descriptor1.ColorSpace,
                    descriptor1.BitsPerColor,
                    descriptor1.MinLuminance,
                    descriptor1.MaxLuminance,
                    descriptor1.MaxFullFrameLuminance
                );
            }
            output_index += 1;
        }
        adapter_index += 1;
    }
    Ok(())
}

fn coordinate(name: &str, default: i32) -> i32 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn extent(name: &str, default: u32) -> u32 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

#[test]
#[ignore = "requires an interactive Windows desktop with visible non-black content"]
fn native_dxgi_probe_captures_visible_content_without_an_overlay() {
    print_outputs().expect("DXGI output enumeration should succeed");
    let region = PhysicalRect {
        x: coordinate("AIOSON_PROBE_X", 230),
        y: coordinate("AIOSON_PROBE_Y", 190),
        width: extent("AIOSON_PROBE_WIDTH", 600),
        height: extent("AIOSON_PROBE_HEIGHT", 370),
    };
    let frame = WindowsDxgiBackend
        .capture_region(region)
        .expect("DXGI should capture the interactive desktop");
    let brightest_channel = frame
        .pixels
        .chunks_exact(4)
        .map(|pixel| pixel[0].max(pixel[1]).max(pixel[2]))
        .max()
        .unwrap_or(0);

    assert!(
        brightest_channel > 8,
        "DXGI returned an entirely black frame for {region:?}"
    );
    println!(
        "DXGI probe captured {}x{} with brightest channel {}",
        frame.width, frame.height, brightest_channel
    );
}
