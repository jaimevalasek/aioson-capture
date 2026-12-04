use std::{
    slice,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use windows::{
    Win32::{
        Foundation::HMODULE,
        Graphics::{
            Direct3D::D3D_DRIVER_TYPE_UNKNOWN,
            Direct3D11::{
                D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAP_READ,
                D3D11_MAPPED_SUBRESOURCE, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC,
                D3D11_USAGE_STAGING, D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext,
                ID3D11Texture2D,
            },
            Dxgi::Common::{
                DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_MODE_ROTATION, DXGI_MODE_ROTATION_IDENTITY,
                DXGI_MODE_ROTATION_ROTATE90, DXGI_MODE_ROTATION_ROTATE180,
                DXGI_MODE_ROTATION_ROTATE270,
            },
            Dxgi::{
                CreateDXGIFactory1, DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_NOT_FOUND,
                DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO, IDXGIAdapter, IDXGIAdapter1,
                IDXGIFactory1, IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource,
            },
        },
    },
    core::{Error as WindowsError, Interface},
};

use crate::{
    AppError, AppResult,
    capture::{
        backend::CaptureBackend,
        protection,
        geometry::{
            DisplayRotation, PhysicalRect, RgbaFrame, crop_rgba, rotate_bgra_to_rgba,
            validate_selection,
        },
    },
};

use super::windows_gdi::WindowsGdiBackend;

const MAX_MAPPED_FRAME_BYTES: usize = 192 * 1024 * 1024;

pub struct WindowsDxgiBackend;

impl CaptureBackend for WindowsDxgiBackend {
    fn capture_region(&self, region: PhysicalRect) -> AppResult<RgbaFrame> {
        self.capture_region_with_recovery(region)
            .map(|(frame, _)| frame)
    }
}

impl WindowsDxgiBackend {
    /// Captura pelo Desktop Duplication e, se o quadro tem pixels pretos, mescla
    /// os do GDI nessas posições (CAP-adjustable-selection-protected). Devolve
    /// também os blocos recuperados, relativos à origem de `region`.
    ///
    /// Sem nenhum pixel com conteúdo, o quadro do DXGI não serve: uma falha do
    /// GDI aí vira erro, como antes da mescla. Com conteúdo parcial, a falha do
    /// GDI só deixa o quadro como o DXGI o entregou.
    pub fn capture_region_with_recovery(
        &self,
        region: PhysicalRect,
    ) -> AppResult<(RgbaFrame, Vec<PhysicalRect>)> {
        let dxgi_result = match capture_once(region) {
            Err(NativeFailure::AccessLost) => capture_once(region),
            result => result,
        };
        let mut frame = match dxgi_result {
            Ok(frame) => frame,
            Err(NativeFailure::AccessLost | NativeFailure::Timeout)
            | Err(NativeFailure::Windows(_)) => {
                return WindowsGdiBackend
                    .capture_region(region)
                    .map(|frame| (frame, Vec::new()));
            }
            Err(error) => return Err(error.into_app()),
        };
        if !protection::has_black_pixels(&frame) {
            return Ok((frame, Vec::new()));
        }
        match WindowsGdiBackend.capture_region(region) {
            Ok(fallback) => {
                let recovered = protection::merge_black_pixels(&mut frame, &fallback);
                Ok((frame, recovered))
            }
            Err(error) if protection::is_fully_black(&frame) => Err(error),
            Err(_) => Ok((frame, Vec::new())),
        }
    }
}

pub struct LocatedOutput {
    pub adapter: IDXGIAdapter1,
    pub output: IDXGIOutput1,
    pub bounds: PhysicalRect,
    pub rotation: DisplayRotation,
}

/// Uma gravação de vídeo está com a duplicação de desktop presa.
///
/// `DuplicateOutput` é exclusiva por saída e por processo: com a gravação ativa,
/// um screenshot falharia dentro do ramo `NativeFailure::Windows(_)`, que
/// degrada em silêncio para o GDI e devolveria um quadro preto — além de zerar o
/// cache global de device no caminho. Recusar aqui, antes de tocar no cache, é o
/// que transforma isso numa mensagem em vez de numa captura errada.
static VIDEO_SESSION_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn set_video_session_active(active: bool) {
    VIDEO_SESSION_ACTIVE.store(active, Ordering::SeqCst);
}

pub fn video_session_active() -> bool {
    VIDEO_SESSION_ACTIVE.load(Ordering::SeqCst)
}

/// Output DXGI que contém a região, junto do adaptador que o serve.
///
/// A gravação de vídeo não pode usar o cache de `capture_once`: ela precisa de
/// uma duplicação própria e persistente, viva do início ao fim da sessão.
pub fn locate_output_for(region: PhysicalRect) -> AppResult<LocatedOutput> {
    unsafe { locate_output(region) }.map_err(NativeFailure::into_app)
}

/// Device D3D11 no mesmo adaptador do output, para a duplicação da gravação.
pub fn create_duplication_device(
    adapter: &IDXGIAdapter1,
) -> AppResult<(ID3D11Device, ID3D11DeviceContext)> {
    unsafe { create_device(adapter) }.map_err(NativeFailure::into_app)
}

struct CachedOutput {
    output: IDXGIOutput1,
    bounds: PhysicalRect,
    rotation: DisplayRotation,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
}

static OUTPUT_CACHE: OnceLock<Mutex<Option<CachedOutput>>> = OnceLock::new();

#[derive(Debug)]
enum NativeFailure {
    AccessLost,
    Timeout,
    App(AppError),
    Windows(WindowsError),
}

impl NativeFailure {
    fn from_windows(error: WindowsError) -> Self {
        if error.code() == DXGI_ERROR_ACCESS_LOST {
            Self::AccessLost
        } else if error.code() == DXGI_ERROR_WAIT_TIMEOUT {
            Self::Timeout
        } else {
            Self::Windows(error)
        }
    }

    fn into_app(self) -> AppError {
        match self {
            Self::AccessLost => AppError::target_lost(
                "O display mudou durante a captura. Tente selecionar novamente.",
            ),
            Self::Timeout => AppError::capture_unavailable(
                "O display não entregou um frame a tempo. Tente novamente.",
            ),
            Self::App(error) => error,
            Self::Windows(error) => AppError::capture_unavailable(format!(
                "Desktop Duplication indisponível (HRESULT {:#010x}).",
                error.code().0 as u32
            )),
        }
    }
}

impl From<WindowsError> for NativeFailure {
    fn from(value: WindowsError) -> Self {
        Self::from_windows(value)
    }
}

impl From<AppError> for NativeFailure {
    fn from(value: AppError) -> Self {
        Self::App(value)
    }
}

fn capture_once(region: PhysicalRect) -> Result<RgbaFrame, NativeFailure> {
    if video_session_active() {
        // `App` propaga: nunca cai no fallback GDI nem invalida o cache.
        return Err(NativeFailure::App(AppError::new(
            "capture_busy",
            "Uma gravação de vídeo está usando este display. Pare a gravação para capturar de novo.",
            true,
        )));
    }
    let cache = OUTPUT_CACHE.get_or_init(|| Mutex::new(None));
    let mut cached = cache.lock().map_err(|_| {
        NativeFailure::App(AppError::capture_unavailable(
            "O cache de captura precisa ser reiniciado.",
        ))
    })?;
    if !cached
        .as_ref()
        .is_some_and(|current| current.bounds.contains(region))
    {
        *cached = Some(unsafe { create_cached_output(region)? });
    }
    let current = cached.as_ref().ok_or_else(|| {
        NativeFailure::App(AppError::capture_unavailable(
            "O display não pôde ser preparado para captura.",
        ))
    })?;
    let result = unsafe { capture_from_cached_output(current, region) };
    if matches!(
        &result,
        Err(NativeFailure::AccessLost | NativeFailure::Windows(_))
    ) {
        *cached = None;
    }
    result
}

pub fn prewarm(region: PhysicalRect) -> AppResult<()> {
    let cache = OUTPUT_CACHE.get_or_init(|| Mutex::new(None));
    let mut cached = cache
        .lock()
        .map_err(|_| AppError::capture_unavailable("O cache de captura precisa ser reiniciado."))?;
    if !cached
        .as_ref()
        .is_some_and(|current| current.bounds.contains(region))
    {
        *cached = Some(unsafe { create_cached_output(region) }.map_err(NativeFailure::into_app)?);
    }
    Ok(())
}

unsafe fn create_cached_output(region: PhysicalRect) -> Result<CachedOutput, NativeFailure> {
    let located = unsafe { locate_output(region)? };
    let (device, context) = unsafe { create_device(&located.adapter)? };
    Ok(CachedOutput {
        output: located.output,
        bounds: located.bounds,
        rotation: located.rotation,
        device,
        context,
    })
}

unsafe fn capture_from_cached_output(
    cached: &CachedOutput,
    region: PhysicalRect,
) -> Result<RgbaFrame, NativeFailure> {
    validate_selection(region, cached.bounds)?;
    let local_region = PhysicalRect {
        x: region.x - cached.bounds.x,
        y: region.y - cached.bounds.y,
        width: region.width,
        height: region.height,
    };

    let duplication = unsafe { cached.output.DuplicateOutput(&cached.device) }
        .map_err(NativeFailure::from_windows)?;
    let full_frame = unsafe {
        acquire_rgba_frame(
            &duplication,
            &cached.device,
            &cached.context,
            cached.rotation,
        )?
    };

    if full_frame.width != cached.bounds.width || full_frame.height != cached.bounds.height {
        return Err(NativeFailure::App(AppError::capture_unavailable(
            "A orientação retornada pelo driver não corresponde ao display ativo.",
        )));
    }
    crop_rgba(&full_frame, local_region).map_err(NativeFailure::App)
}

unsafe fn locate_output(region: PhysicalRect) -> Result<LocatedOutput, NativeFailure> {
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1()? };
    let mut adapter_index = 0_u32;

    loop {
        let adapter = match unsafe { factory.EnumAdapters1(adapter_index) } {
            Ok(adapter) => adapter,
            Err(error) if error.code() == DXGI_ERROR_NOT_FOUND => break,
            Err(error) => return Err(NativeFailure::from_windows(error)),
        };
        adapter_index += 1;
        let mut output_index = 0_u32;

        loop {
            let output = match unsafe { adapter.EnumOutputs(output_index) } {
                Ok(output) => output,
                Err(error) if error.code() == DXGI_ERROR_NOT_FOUND => break,
                Err(error) => return Err(NativeFailure::from_windows(error)),
            };
            output_index += 1;
            let descriptor = unsafe { output.GetDesc()? };
            if !descriptor.AttachedToDesktop.as_bool() {
                continue;
            }
            let desktop = descriptor.DesktopCoordinates;
            let width = u32::try_from(desktop.right - desktop.left).map_err(|_| {
                NativeFailure::App(AppError::capture_unavailable(
                    "O driver retornou uma largura de display inválida.",
                ))
            })?;
            let height = u32::try_from(desktop.bottom - desktop.top).map_err(|_| {
                NativeFailure::App(AppError::capture_unavailable(
                    "O driver retornou uma altura de display inválida.",
                ))
            })?;
            let bounds = PhysicalRect {
                x: desktop.left,
                y: desktop.top,
                width,
                height,
            };
            if bounds.contains(region) {
                return Ok(LocatedOutput {
                    adapter,
                    output: output.cast()?,
                    bounds,
                    rotation: display_rotation(descriptor.Rotation)?,
                });
            }
        }
    }

    Err(NativeFailure::App(AppError::target_lost(
        "Nenhum output DXGI contém toda a região selecionada.",
    )))
}

fn display_rotation(rotation: DXGI_MODE_ROTATION) -> Result<DisplayRotation, NativeFailure> {
    if rotation == DXGI_MODE_ROTATION_IDENTITY || rotation.0 == 0 {
        Ok(DisplayRotation::Identity)
    } else if rotation == DXGI_MODE_ROTATION_ROTATE90 {
        Ok(DisplayRotation::Rotate90)
    } else if rotation == DXGI_MODE_ROTATION_ROTATE180 {
        Ok(DisplayRotation::Rotate180)
    } else if rotation == DXGI_MODE_ROTATION_ROTATE270 {
        Ok(DisplayRotation::Rotate270)
    } else {
        Err(NativeFailure::App(AppError::capture_unavailable(
            "A rotação do display não é reconhecida.",
        )))
    }
}

unsafe fn create_device(
    adapter: &IDXGIAdapter1,
) -> Result<(ID3D11Device, ID3D11DeviceContext), NativeFailure> {
    let adapter_base: IDXGIAdapter = adapter.cast()?;
    let mut device = None;
    let mut context = None;
    unsafe {
        D3D11CreateDevice(
            &adapter_base,
            D3D_DRIVER_TYPE_UNKNOWN,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )?;
    }
    let device = device.ok_or_else(|| {
        NativeFailure::App(AppError::capture_unavailable(
            "O driver não criou o dispositivo D3D11.",
        ))
    })?;
    let context = context.ok_or_else(|| {
        NativeFailure::App(AppError::capture_unavailable(
            "O driver não criou o contexto D3D11.",
        ))
    })?;
    Ok((device, context))
}

unsafe fn acquire_rgba_frame(
    duplication: &IDXGIOutputDuplication,
    device: &ID3D11Device,
    context: &ID3D11DeviceContext,
    rotation: DisplayRotation,
) -> Result<RgbaFrame, NativeFailure> {
    let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
    let mut desktop_resource: Option<IDXGIResource> = None;
    let mut acquired = false;

    for _ in 0..3 {
        match unsafe { duplication.AcquireNextFrame(120, &mut frame_info, &mut desktop_resource) } {
            Ok(()) => {
                acquired = true;
                break;
            }
            Err(error) if error.code() == DXGI_ERROR_WAIT_TIMEOUT => continue,
            Err(error) => return Err(NativeFailure::from_windows(error)),
        }
    }
    if !acquired {
        return Err(NativeFailure::Timeout);
    }

    let result = (|| -> Result<RgbaFrame, NativeFailure> {
        // `ProtectedContentMaskedOut` não interrompe mais a captura: os pixels
        // mascarados chegam pretos e `capture_region_with_recovery` tenta o GDI
        // neles. O que nenhum caminho entregar fica preto, e a barra avisa quando
        // o Windows declara a janela protegida (AC-adjustable-selection-17).
        let resource = desktop_resource.take().ok_or_else(|| {
            NativeFailure::App(AppError::capture_unavailable(
                "Desktop Duplication não retornou o frame adquirido.",
            ))
        })?;
        let texture: ID3D11Texture2D = resource.cast()?;
        let mut descriptor = D3D11_TEXTURE2D_DESC::default();
        unsafe { texture.GetDesc(&mut descriptor) };
        if descriptor.Format != DXGI_FORMAT_B8G8R8A8_UNORM {
            return Err(NativeFailure::App(AppError::capture_unavailable(
                "O formato retornado pelo driver não é BGRA8.",
            )));
        }

        let mut staging_descriptor = descriptor;
        staging_descriptor.Usage = D3D11_USAGE_STAGING;
        staging_descriptor.BindFlags = 0;
        staging_descriptor.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        staging_descriptor.MiscFlags = 0;
        let mut staging: Option<ID3D11Texture2D> = None;
        unsafe { device.CreateTexture2D(&staging_descriptor, None, Some(&mut staging))? };
        let staging = staging.ok_or_else(|| {
            NativeFailure::App(AppError::capture_unavailable(
                "O driver não criou o buffer de leitura.",
            ))
        })?;
        unsafe { context.CopyResource(&staging, &texture) };

        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        unsafe { context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))? };
        let mapped_length = usize::try_from(mapped.RowPitch)
            .ok()
            .and_then(|pitch| pitch.checked_mul(usize::try_from(descriptor.Height).ok()?))
            .filter(|length| *length <= MAX_MAPPED_FRAME_BYTES);
        let Some(mapped_length) = mapped_length else {
            unsafe { context.Unmap(&staging, 0) };
            return Err(NativeFailure::App(AppError::capture_unavailable(
                "O buffer mapeado excede o limite de memória.",
            )));
        };
        if mapped.pData.is_null() {
            unsafe { context.Unmap(&staging, 0) };
            return Err(NativeFailure::App(AppError::capture_unavailable(
                "O driver retornou um buffer de frame nulo.",
            )));
        }
        let mapped_bytes =
            unsafe { slice::from_raw_parts(mapped.pData.cast::<u8>(), mapped_length).to_vec() };
        unsafe { context.Unmap(&staging, 0) };

        rotate_bgra_to_rgba(
            &mapped_bytes,
            descriptor.Width,
            descriptor.Height,
            usize::try_from(mapped.RowPitch).unwrap_or(0),
            rotation,
        )
        .map_err(NativeFailure::App)
    })();

    let release_result = unsafe { duplication.ReleaseFrame() };
    match (result, release_result) {
        (Ok(frame), Ok(())) => Ok(frame),
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(NativeFailure::from_windows(error)),
    }
}
