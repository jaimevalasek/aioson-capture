//! A sessão de gravação: duplicação persistente, relógio e entrega ao encoder.
//!
//! Três decisões governam este arquivo.
//!
//! **Threads próprias.** Os workers do app rodam em `spawn_blocking`, cujo pool é
//! reaproveitado entre tarefas. Iniciar COM ali vazaria um apartamento para a
//! próxima tarefa, então a gravação usa `std::thread` nomeadas. São duas: a de
//! captura, dona do device D3D11 e da duplicação, e a do encoder, dona exclusiva
//! do sink writer. Objeto COM não atravessa thread; cada uma cria o seu.
//!
//! **O relógio manda.** O PTS de cada quadro sai do tempo decorrido de verdade,
//! não de um contador de frames. Sob carga a imagem perde suavidade e a duração
//! continua igual à do relógio (RULE-video-recording-10) — o contrário viraria
//! uma gravação de dez minutos num arquivo acelerado de quatro.
//!
//! **A duplicação é exclusiva.** Ela fica presa por toda a sessão, então o
//! caminho de screenshot recusa enquanto ela existe, em vez de degradar em
//! silêncio para o GDI e devolver um quadro preto.

use std::{
    path::{Path, PathBuf},
    slice,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
        mpsc::{self, Receiver, SyncSender, TrySendError},
    },
    thread,
    time::{Duration, Instant},
};

use windows::{
    Win32::Graphics::{
        Direct3D11::{
            D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_TEXTURE2D_DESC,
            D3D11_USAGE_STAGING, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
        },
        Dxgi::{
            Common::DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_ERROR_WAIT_TIMEOUT,
            DXGI_OUTDUPL_FRAME_INFO, DXGI_OUTDUPL_POINTER_SHAPE_INFO,
            DXGI_OUTDUPL_POINTER_SHAPE_TYPE_COLOR, DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MASKED_COLOR,
            DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MONOCHROME, IDXGIOutput1, IDXGIOutputDuplication,
            IDXGIResource,
        },
    },
    Win32::Storage::FileSystem::GetDiskFreeSpaceExW,
    core::{HSTRING, Interface},
};

use crate::{
    AppError, AppResult,
    capture::{
        geometry::{DisplayRotation, PhysicalRect},
        windows_dxgi,
    },
    shell::{RECORDING_CANCEL, RECORDING_RUNNING, RECORDING_STOP, VIDEO_PAUSED,
        VIDEO_PAUSE_REQUESTED, VIDEO_RESUME_REQUESTED},
    video::{
        AudioControl, PosterFrame, VIDEO_DISK_FLOOR_BYTES, VIDEO_DISK_WARNING_BYTES,
        VideoFinishReason, VideoPhase, VideoRunReport, VideoTick,
        audio::AudioCapture,
        cursor::{CursorShape, CursorShapeKind, CursorState, composite_cursor},
        encoder::{
            AUDIO_SAMPLE_RATE, HUNDRED_NANOS_PER_SECOND, MediaRuntime, VIDEO_FRAMES_PER_SECOND,
            VideoEncoder, audio_frames_until, frame_duration, pcm_len_for_frames, slot_timestamp,
            timeline_slot,
        },
        frame::{BgraFrame, bgra_to_nv12, crop_rotate_bgra},
    },
};

/// Teto do buffer mapeado, no mesmo espírito do backend de screenshot: uma
/// textura absurda vira erro em vez de tentativa de alocação.
const MAX_MAPPED_FRAME_BYTES: usize = 192 * 1024 * 1024;
/// Teto da forma do ponteiro. Cursores reais têm alguns kilobytes.
const MAX_POINTER_SHAPE_BYTES: u32 = 1024 * 1024;
/// Intervalo entre tentativas de recriar a duplicação perdida.
const DUPLICATION_RETRY_INTERVAL: Duration = Duration::from_millis(100);
/// Cadência do progresso enviado ao HUD.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(250);
/// Cadência da checagem de espaço em disco.
const DISK_CHECK_INTERVAL: Duration = Duration::from_secs(1);
/// Teto do bloqueio em `AcquireNextFrame`. Mantém a resposta a Parar e Cancelar
/// dentro de um quadro mesmo com a tela completamente parada.
const ACQUIRE_TIMEOUT_CEILING_MS: u32 = 32;

enum EncoderCommand {
    Frame {
        nv12: Vec<u8>,
        timestamp_100ns: i64,
        duration_100ns: i64,
    },
    Pause(mpsc::Sender<()>),
    Resume(mpsc::Sender<()>),
}

enum AcquireOutcome {
    Updated,
    Idle,
    Lost,
}

enum RecreateOutcome {
    Recovered,
    Retry,
    TargetLost(String),
}

/// Marca a duplicação como presa enquanto a sessão existir, em qualquer saída.
struct ExclusiveDisplay;

impl ExclusiveDisplay {
    fn acquire() -> Self {
        windows_dxgi::set_video_session_active(true);
        Self
    }
}

impl Drop for ExclusiveDisplay {
    fn drop(&mut self) {
        windows_dxgi::set_video_session_active(false);
    }
}

struct Duplication {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    output: IDXGIOutput1,
    duplication: Option<IDXGIOutputDuplication>,
    staging: Option<ID3D11Texture2D>,
    bounds: PhysicalRect,
    rotation: DisplayRotation,
}

impl Duplication {
    fn create(region: PhysicalRect) -> AppResult<Self> {
        let located = windows_dxgi::locate_output_for(region)?;
        let (device, context) = windows_dxgi::create_duplication_device(&located.adapter)?;
        let duplication = unsafe { located.output.DuplicateOutput(&device) }.map_err(|_| {
            AppError::capture_unavailable(
                "O Windows não liberou a duplicação deste display para gravar. Feche outro gravador de tela e tente de novo.",
            )
        })?;
        Ok(Self {
            device,
            context,
            output: located.output,
            duplication: Some(duplication),
            staging: None,
            bounds: located.bounds,
            rotation: located.rotation,
        })
    }

    /// Região em coordenadas do desktop locais ao display, que são as mesmas em
    /// que a duplicação informa a posição do ponteiro.
    fn local_region(&self, region: PhysicalRect) -> PhysicalRect {
        PhysicalRect {
            x: region.x - self.bounds.x,
            y: region.y - self.bounds.y,
            width: region.width,
            height: region.height,
        }
    }

    /// Recria o que o `ACCESS_LOST` derrubou.
    ///
    /// Prompt de UAC, tela de bloqueio, troca de resolução e reset de driver
    /// derrubam a duplicação e são certos numa gravação de dez minutos. Enquanto
    /// o output continuar existindo a gravação segue viva congelando o último
    /// quadro; só quando ele some do `EnumOutputs` é que a região deixou mesmo de
    /// existir.
    fn recreate(&mut self, region: PhysicalRect) -> RecreateOutcome {
        self.duplication = None;
        self.staging = None;
        let located = match windows_dxgi::locate_output_for(region) {
            Ok(located) => located,
            Err(error) => return RecreateOutcome::TargetLost(error.message),
        };
        let Ok((device, context)) = windows_dxgi::create_duplication_device(&located.adapter) else {
            return RecreateOutcome::Retry;
        };
        let Ok(duplication) = (unsafe { located.output.DuplicateOutput(&device) }) else {
            return RecreateOutcome::Retry;
        };
        self.device = device;
        self.context = context;
        self.output = located.output;
        self.bounds = located.bounds;
        self.rotation = located.rotation;
        self.duplication = Some(duplication);
        RecreateOutcome::Recovered
    }

    fn acquire(
        &mut self,
        timeout_ms: u32,
        region: PhysicalRect,
        desktop: &mut Option<BgraFrame>,
        cursor: &mut CursorState,
    ) -> AcquireOutcome {
        let Some(duplication) = self.duplication.clone() else {
            return AcquireOutcome::Lost;
        };
        let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut resource: Option<IDXGIResource> = None;
        match unsafe { duplication.AcquireNextFrame(timeout_ms, &mut info, &mut resource) } {
            Ok(()) => {}
            Err(error) if error.code() == DXGI_ERROR_WAIT_TIMEOUT => return AcquireOutcome::Idle,
            Err(_) => return AcquireOutcome::Lost,
        }

        // `LastPresentTime` zerado significa que só o ponteiro andou: copiar a
        // textura nesse caso seria trabalho puro, trinta vezes por segundo.
        let mut updated = false;
        if info.LastPresentTime != 0
            && let Some(resource) = resource.as_ref()
            && let Some(frame) = self.read_region(resource, region)
        {
            *desktop = Some(frame);
            updated = true;
        }
        if info.LastMouseUpdateTime != 0 {
            cursor.visible = info.PointerPosition.Visible.as_bool();
            cursor.x = info.PointerPosition.Position.x;
            cursor.y = info.PointerPosition.Position.y;
            updated = true;
        }
        if info.PointerShapeBufferSize > 0 {
            // A forma só chega quando muda; fora disso o cache é a única cópia.
            self.read_pointer_shape(&duplication, info.PointerShapeBufferSize, cursor);
            updated = true;
        }

        if unsafe { duplication.ReleaseFrame() }.is_err() {
            return AcquireOutcome::Lost;
        }
        if updated {
            AcquireOutcome::Updated
        } else {
            AcquireOutcome::Idle
        }
    }

    fn ensure_staging(&mut self, descriptor: &D3D11_TEXTURE2D_DESC) -> bool {
        if let Some(staging) = self.staging.as_ref() {
            let mut current = D3D11_TEXTURE2D_DESC::default();
            unsafe { staging.GetDesc(&mut current) };
            if current.Width == descriptor.Width && current.Height == descriptor.Height {
                return true;
            }
        }
        let mut staging_descriptor = *descriptor;
        staging_descriptor.Usage = D3D11_USAGE_STAGING;
        staging_descriptor.BindFlags = 0;
        staging_descriptor.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        staging_descriptor.MiscFlags = 0;
        let mut staging: Option<ID3D11Texture2D> = None;
        let created = unsafe {
            self.device
                .CreateTexture2D(&staging_descriptor, None, Some(&mut staging))
        };
        if created.is_err() {
            return false;
        }
        self.staging = staging;
        self.staging.is_some()
    }

    fn read_region(&mut self, resource: &IDXGIResource, region: PhysicalRect) -> Option<BgraFrame> {
        let texture: ID3D11Texture2D = resource.cast().ok()?;
        let mut descriptor = D3D11_TEXTURE2D_DESC::default();
        unsafe { texture.GetDesc(&mut descriptor) };
        if descriptor.Format != DXGI_FORMAT_B8G8R8A8_UNORM || !self.ensure_staging(&descriptor) {
            return None;
        }
        let staging = self.staging.as_ref()?;
        unsafe { self.context.CopyResource(staging, &texture) };

        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        unsafe {
            self.context
                .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
        }
        .ok()?;
        let row_pitch = usize::try_from(mapped.RowPitch).unwrap_or(0);
        let mapped_length = row_pitch
            .checked_mul(usize::try_from(descriptor.Height).unwrap_or(0))
            .filter(|length| *length > 0 && *length <= MAX_MAPPED_FRAME_BYTES);
        let frame = match (mapped_length, mapped.pData.is_null()) {
            (Some(length), false) => {
                // SAFETY: o mapeamento entregou `length` bytes legíveis e o
                // `Unmap` logo abaixo encerra o empréstimo.
                let bytes = unsafe { slice::from_raw_parts(mapped.pData.cast::<u8>(), length) };
                crop_rotate_bgra(
                    bytes,
                    descriptor.Width,
                    descriptor.Height,
                    row_pitch,
                    self.rotation,
                    region,
                )
                .ok()
            }
            _ => None,
        };
        unsafe { self.context.Unmap(staging, 0) };
        frame
    }

    fn read_pointer_shape(
        &self,
        duplication: &IDXGIOutputDuplication,
        size: u32,
        cursor: &mut CursorState,
    ) {
        if size == 0 || size > MAX_POINTER_SHAPE_BYTES {
            return;
        }
        let mut buffer = vec![0_u8; size as usize];
        let mut required = 0_u32;
        let mut info = DXGI_OUTDUPL_POINTER_SHAPE_INFO::default();
        let fetched = unsafe {
            duplication.GetFramePointerShape(
                size,
                buffer.as_mut_ptr().cast(),
                &mut required,
                &mut info,
            )
        };
        if fetched.is_err() {
            return;
        }
        let kind = if info.Type == DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MONOCHROME.0 as u32 {
            CursorShapeKind::Monochrome
        } else if info.Type == DXGI_OUTDUPL_POINTER_SHAPE_TYPE_COLOR.0 as u32 {
            CursorShapeKind::Color
        } else if info.Type == DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MASKED_COLOR.0 as u32 {
            CursorShapeKind::MaskedColor
        } else {
            return;
        };
        buffer.truncate(usize::try_from(required).unwrap_or(0).min(size as usize));
        if let Some(shape) = CursorShape::new(
            kind,
            info.Width,
            info.Height,
            usize::try_from(info.Pitch).unwrap_or(0),
            buffer,
        ) {
            cursor.shape = Some(shape);
        }
    }

    /// Primeiro quadro da sessão. Sem ele o vídeo começaria preto até a tela se
    /// mexer, o que numa tela parada pode ser a gravação inteira.
    ///
    /// Recebe a região em coordenadas da mesa virtual — as mesmas que o resto do
    /// app usa — e devolve, junto do quadro, a região já traduzida para o
    /// display, porque `recreate` pode ter trocado o output no meio.
    fn prime(
        &mut self,
        region: PhysicalRect,
    ) -> AppResult<(PhysicalRect, BgraFrame, CursorState)> {
        let mut desktop = None;
        let mut cursor = CursorState::default();
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            let local = self.local_region(region);
            match self.acquire(100, local, &mut desktop, &mut cursor) {
                AcquireOutcome::Lost => {
                    if let RecreateOutcome::TargetLost(message) = self.recreate(region) {
                        return Err(AppError::target_lost(message));
                    }
                    thread::sleep(DUPLICATION_RETRY_INTERVAL);
                }
                AcquireOutcome::Idle | AcquireOutcome::Updated => {}
            }
            if desktop.is_some() {
                break;
            }
        }
        let desktop = desktop.ok_or_else(|| {
            AppError::capture_unavailable(
                "O display não entregou nenhuma imagem para iniciar a gravação.",
            )
        })?;
        Ok((self.local_region(region), desktop, cursor))
    }
}

fn free_disk_bytes(path: &Path) -> Option<u64> {
    let directory = path.parent()?;
    let wide = HSTRING::from(directory.as_os_str());
    let mut free = 0_u64;
    unsafe { GetDiskFreeSpaceExW(&wide, Some(&mut free), None, None) }.ok()?;
    Some(free)
}

struct ActiveClock {
    started: Instant,
    paused_total: Duration,
    paused_at: Option<Instant>,
}

impl ActiveClock {
    fn new() -> Self {
        Self { started: Instant::now(), paused_total: Duration::ZERO, paused_at: None }
    }

    fn pause_at(&mut self, now: Instant) {
        self.paused_at = Some(now);
    }

    fn resume_at(&mut self, now: Instant) {
        if let Some(paused_at) = self.paused_at.take() {
            self.paused_total += now.duration_since(paused_at);
        }
    }

    fn elapsed_at(&self, now: Instant) -> Duration {
        self.paused_at.unwrap_or(now).duration_since(self.started)
            .saturating_sub(self.paused_total)
    }

    fn elapsed(&self) -> Duration { self.elapsed_at(Instant::now()) }

    fn elapsed_100ns(&self) -> i64 {
        i64::try_from(self.elapsed().as_nanos() / 100).unwrap_or(i64::MAX)
    }

    fn elapsed_ms(&self) -> u64 {
        u64::try_from(self.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

/// Loop do encoder. É o dono exclusivo do sink writer **e das fontes de áudio**:
/// objeto COM não atravessa thread, e manter as duas coisas aqui evita um
/// terceiro apartamento só para o WASAPI.
///
/// A faixa de áudio é preenchida até o instante que o vídeo já alcançou. Quem
/// manda é a linha do tempo, não as fontes — é isso que mantém som e imagem
/// alinhados no fim de dez minutos (RULE-video-recording-09).
fn encode_loop(
    path: PathBuf,
    width: u32,
    height: u32,
    audio_control: Arc<AudioControl>,
    ready: mpsc::Sender<AppResult<()>>,
    commands: Receiver<EncoderCommand>,
) -> Option<AppError> {
    // Declarada primeiro: solta COM e Media Foundation depois de todo objeto COM
    // desta thread.
    let _runtime = match MediaRuntime::enter() {
        Ok(runtime) => runtime,
        Err(error) => {
            let _ = ready.send(Err(error.clone()));
            return Some(error);
        }
    };
    let encoder = match VideoEncoder::create(&path, width, height, VIDEO_FRAMES_PER_SECOND) {
        Ok(encoder) => encoder,
        Err(error) => {
            let _ = ready.send(Err(error.clone()));
            return Some(error);
        }
    };
    if ready.send(Ok(())).is_err() {
        return None;
    }

    // As fontes abrem depois do `ready`: uma fonte ausente nunca pode atrasar
    // nem impedir o início da gravação (RULE-video-recording-03).
    let mut sources = Some(AudioCapture::start(&audio_control));

    let mut audio_frames_written = 0_u64;
    let mut failure = None;
    while let Ok(command) = commands.recv() {
        let (nv12, timestamp_100ns, duration_100ns) = match command {
            EncoderCommand::Pause(ack) => {
                // A fila ordenada garante que todos os quadros anteriores já
                // consumiram o áudio correspondente antes de fechar o WASAPI.
                drop(sources.take());
                let _ = ack.send(());
                continue;
            }
            EncoderCommand::Resume(ack) => {
                sources = Some(AudioCapture::start(&audio_control));
                let _ = ack.send(());
                continue;
            }
            EncoderCommand::Frame { nv12, timestamp_100ns, duration_100ns } =>
                (nv12, timestamp_100ns, duration_100ns),
        };
        if let Err(error) = encoder.write_video(&nv12, timestamp_100ns, duration_100ns) {
            failure = Some(error);
            break;
        }
        let target = audio_frames_until(timestamp_100ns.saturating_add(duration_100ns));
        if target > audio_frames_written {
            let count = target - audio_frames_written;
            let pcm = sources.as_mut().expect("audio source open while recording")
                .take_pcm(usize::try_from(count).unwrap_or(0), &audio_control);
            debug_assert_eq!(pcm.len(), pcm_len_for_frames(count));
            let start = i64::try_from(
                audio_frames_written * (HUNDRED_NANOS_PER_SECOND as u64)
                    / u64::from(AUDIO_SAMPLE_RATE),
            )
            .unwrap_or(0);
            let span = i64::try_from(
                count * (HUNDRED_NANOS_PER_SECOND as u64) / u64::from(AUDIO_SAMPLE_RATE),
            )
            .unwrap_or(0);
            if let Err(error) = encoder.write_audio(&pcm, start, span) {
                failure = Some(error);
                break;
            }
            audio_frames_written = target;
        }
    }
    // Soltar as fontes antes do `Finalize`: elas são objetos COM desta thread e
    // o runtime só pode ser desmontado depois de todos eles.
    drop(sources);

    // Fechar depois de uma falha de escrita ainda vale a pena: o que já está no
    // disco é reproduzível, e o `Finalize` só acrescenta o índice final.
    if let Err(error) = encoder.finalize() {
        failure = failure.or(Some(error));
    }
    failure
}

/// Executa a gravação inteira nesta thread e devolve o que aconteceu.
///
/// `ready` recebe o veredito da preparação: enquanto ele não chega, nenhuma
/// janela de gravação apareceu e nenhum arquivo ficou para trás. É o que faz
/// "encoder indisponível" virar mensagem em vez de gravação vazia
/// (BR-video-recording-01).
pub fn run(
    region: PhysicalRect,
    path: &Path,
    control: &AtomicU8,
    audio_control: &Arc<AudioControl>,
    ready: &SyncSender<AppResult<()>>,
    on_tick: &dyn Fn(VideoTick),
) -> Option<VideoRunReport> {
    let _exclusive = ExclusiveDisplay::acquire();

    let (encoder_ready_sender, encoder_ready) = mpsc::channel();
    let (frames, frame_commands) = mpsc::sync_channel::<EncoderCommand>(3);
    let encoder_path = path.to_path_buf();
    let encoder_audio = Arc::clone(audio_control);
    let encoder_thread = thread::Builder::new()
        .name("aioson-video-encoder".to_string())
        .spawn(move || {
            encode_loop(
                encoder_path,
                region.width,
                region.height,
                encoder_audio,
                encoder_ready_sender,
                frame_commands,
            )
        });
    let Ok(encoder_thread) = encoder_thread else {
        let error = AppError::internal("A thread do encoder de vídeo não pôde ser criada.");
        let _ = ready.send(Err(error));
        return None;
    };

    let prepared = (|| -> AppResult<(Duplication, PhysicalRect, BgraFrame, CursorState)> {
        let mut duplication = Duplication::create(region)?;
        let (local, desktop, cursor) = duplication.prime(region)?;
        let encoder_result = encoder_ready
            .recv_timeout(Duration::from_secs(20))
            .unwrap_or_else(|_| {
                Err(AppError::internal(
                    "O encoder de vídeo não respondeu a tempo.",
                ))
            });
        encoder_result?;
        Ok((duplication, local, desktop, cursor))
    })();

    let (mut duplication, mut local, primed, mut cursor) = match prepared {
        Ok(prepared) => prepared,
        Err(error) => {
            let _ = ready.send(Err(error));
            drop(frames);
            let _ = encoder_thread.join();
            // Nada de arquivo pela metade quando a gravação nem começou.
            let _ = std::fs::remove_file(path);
            return None;
        }
    };
    if ready.send(Ok(())).is_err() {
        drop(frames);
        let _ = encoder_thread.join();
        let _ = std::fs::remove_file(path);
        return None;
    }

    let mut clock = ActiveClock::new();
    // Último desktop conhecido. Entre duas mudanças de tela ele é reaproveitado:
    // é o que mantém a linha do tempo contínua quando nada se mexe e durante um
    // prompt de UAC, em vez de abrir um buraco no vídeo.
    let mut desktop = Some(primed);
    let mut composed = match BgraFrame::new(region.width, region.height) {
        Ok(frame) => frame,
        Err(error) => {
            drop(frames);
            let _ = encoder_thread.join();
            return Some(VideoRunReport::interrupted(error.message));
        }
    };
    let mut pending: Option<(Vec<u8>, i64)> = None;
    let mut resume_boundary: Option<i64> = None;
    let mut last_slot: i64 = -1;
    let mut frame_count = 0_u64;
    let mut reason = VideoFinishReason::Stopped;
    let mut disk_warning = false;
    let mut last_progress = Instant::now();
    let mut last_disk_check = Instant::now();
    let mut last_recreate_attempt = Instant::now();

    loop {
        let signal = control.load(Ordering::SeqCst);
        if signal == RECORDING_CANCEL {
            reason = VideoFinishReason::Cancelled;
            break;
        }
        if signal == RECORDING_STOP {
            break;
        }

        if signal == VIDEO_PAUSE_REQUESTED {
            clock.pause_at(Instant::now());
            let boundary = clock.elapsed_100ns();
            if let Some((buffer, buffered_at)) = pending.take() {
                // Uma pausa antes do primeiro quadro completo não publica um
                // MP4 vazio. Com conteúdo anterior, a última fração fecha o trecho.
                if frame_count > 0 || boundary >= HUNDRED_NANOS_PER_SECOND / i64::from(VIDEO_FRAMES_PER_SECOND) {
                    if frames.send(EncoderCommand::Frame {
                        nv12: buffer,
                        timestamp_100ns: buffered_at,
                        duration_100ns: frame_duration(buffered_at, boundary),
                    }).is_err() {
                        reason = VideoFinishReason::Interrupted("O encoder encerrou durante a pausa.".to_string());
                        break;
                    }
                    frame_count += 1;
                }
            }
            let (ack_sender, ack_receiver) = mpsc::channel();
            if frames.send(EncoderCommand::Pause(ack_sender)).is_err() || ack_receiver.recv().is_err() {
                reason = VideoFinishReason::Interrupted("O encoder não confirmou a pausa.".to_string());
                break;
            }
            let _ = control.compare_exchange(VIDEO_PAUSE_REQUESTED, VIDEO_PAUSED, Ordering::SeqCst, Ordering::SeqCst);
            on_tick(VideoTick {
                elapsed_ms: clock.elapsed_ms(),
                bytes_written: std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0),
                disk_warning,
                phase: VideoPhase::from_control(control.load(Ordering::SeqCst)),
            });
            continue;
        }
        if signal == VIDEO_PAUSED {
            if last_progress.elapsed() >= PROGRESS_INTERVAL {
                last_progress = Instant::now();
                on_tick(VideoTick {
                    elapsed_ms: clock.elapsed_ms(),
                    bytes_written: std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0),
                    disk_warning,
                    phase: VideoPhase::Paused,
                });
            }
            thread::sleep(Duration::from_millis(20));
            continue;
        }
        if signal == VIDEO_RESUME_REQUESTED {
            match duplication.prime(region) {
                Ok((next_local, next_desktop, next_cursor)) => {
                    local = next_local;
                    desktop = Some(next_desktop);
                    cursor = next_cursor;
                }
                Err(error) => {
                    reason = VideoFinishReason::TargetLost(error.message);
                    break;
                }
            }
            let (ack_sender, ack_receiver) = mpsc::channel();
            if frames.send(EncoderCommand::Resume(ack_sender)).is_err() || ack_receiver.recv().is_err() {
                reason = VideoFinishReason::Interrupted("O encoder não confirmou a retomada.".to_string());
                break;
            }
            if control.compare_exchange(VIDEO_RESUME_REQUESTED, RECORDING_RUNNING, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
                clock.resume_at(Instant::now());
                // Um desktop novo precisa substituir o quadro anterior mesmo
                // quando nenhum pixel mudar depois da retomada.
                resume_boundary = Some(clock.elapsed_100ns());
                last_slot = timeline_slot(clock.elapsed_100ns(), VIDEO_FRAMES_PER_SECOND) - 1;
            }
            on_tick(VideoTick {
                elapsed_ms: clock.elapsed_ms(),
                bytes_written: std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0),
                disk_warning,
                phase: VideoPhase::from_control(control.load(Ordering::SeqCst)),
            });
            continue;
        }

        let slot = timeline_slot(clock.elapsed_100ns(), VIDEO_FRAMES_PER_SECOND);

        if slot > last_slot {
            last_slot = slot;
            let timestamp = resume_boundary.take()
                .map_or_else(|| slot_timestamp(slot, VIDEO_FRAMES_PER_SECOND), |boundary| boundary);
            if let Some((buffer, buffered_at)) = pending.take() {
                let command = EncoderCommand::Frame {
                    nv12: buffer,
                    timestamp_100ns: buffered_at,
                    duration_100ns: frame_duration(buffered_at, timestamp),
                };
                match frames.try_send(command) {
                    Ok(()) => frame_count += 1,
                    // Encoder atrasado: o quadro deste slot é descartado e o
                    // anterior segue pendente, ganhando a duração do buraco. O
                    // vídeo perde suavidade e não perde tempo.
                    Err(TrySendError::Full(command)) => match command {
                        EncoderCommand::Frame { nv12, .. } => pending = Some((nv12, buffered_at)),
                        _ => unreachable!("the capture worker only tries to send frames here"),
                    },
                    Err(TrySendError::Disconnected(_)) => {
                        reason = VideoFinishReason::Interrupted(
                            "O encoder encerrou durante a gravação.".to_string(),
                        );
                        break;
                    }
                }
            }
            if pending.is_none()
                && let Some(current) = desktop.as_ref()
            {
                composed.pixels.copy_from_slice(&current.pixels);
                composite_cursor(&mut composed, local.x, local.y, &cursor);
                let mut buffer = Vec::new();
                if let Err(error) = bgra_to_nv12(&composed, &mut buffer) {
                    reason = VideoFinishReason::Interrupted(error.message);
                    break;
                }
                pending = Some((buffer, timestamp));
            }
        }

        let next_slot_at = slot_timestamp(last_slot + 1, VIDEO_FRAMES_PER_SECOND);
        let wait_100ns = next_slot_at.saturating_sub(clock.elapsed_100ns()).max(0);
        let timeout_ms =
            u32::try_from(wait_100ns / 10_000).unwrap_or(0).min(ACQUIRE_TIMEOUT_CEILING_MS);

        let outcome = duplication.acquire(timeout_ms, local, &mut desktop, &mut cursor);
        if matches!(outcome, AcquireOutcome::Lost)
            && last_recreate_attempt.elapsed() >= DUPLICATION_RETRY_INTERVAL
        {
            last_recreate_attempt = Instant::now();
            match duplication.recreate(region) {
                // O output pode ter voltado com outra origem no desktop virtual
                // (rearranjo de monitores, troca de resolução). Sem recalcular,
                // a gravação seguiria mostrando outro pedaço da tela.
                RecreateOutcome::Recovered => local = duplication.local_region(region),
                RecreateOutcome::Retry => {}
                RecreateOutcome::TargetLost(message) => {
                    reason = VideoFinishReason::TargetLost(message);
                    break;
                }
            }
        }
        if matches!(outcome, AcquireOutcome::Lost) && timeout_ms == 0 {
            // Sem duplicação viva o `acquire` volta na hora; sem esta pausa o
            // laço viraria espera ocupada em cima de um prompt de UAC.
            thread::sleep(Duration::from_millis(4));
        }

        if last_disk_check.elapsed() >= DISK_CHECK_INTERVAL {
            last_disk_check = Instant::now();
            if let Some(free) = free_disk_bytes(path) {
                disk_warning = free < VIDEO_DISK_WARNING_BYTES;
                if free < VIDEO_DISK_FLOOR_BYTES {
                    reason = VideoFinishReason::DiskExhausted(
                        "O disco ficou sem espaço; a gravação foi encerrada e o vídeo até aqui foi preservado."
                            .to_string(),
                    );
                    break;
                }
            }
        }

        if last_progress.elapsed() >= PROGRESS_INTERVAL {
            last_progress = Instant::now();
            on_tick(VideoTick {
                elapsed_ms: clock.elapsed_ms(),
                bytes_written: std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0),
                disk_warning,
                phase: VideoPhase::from_control(control.load(Ordering::SeqCst)),
            });
        }
    }

    let final_100ns = clock.elapsed_100ns();
    if reason != VideoFinishReason::Cancelled
        && let Some((buffer, buffered_at)) = pending.take()
    {
        // O último quadro segura o resto do relógio: é o que faz a duração do
        // arquivo bater com o tempo que o HUD marcou (AC-video-recording-15).
        let duration = frame_duration(buffered_at, final_100ns);
        if frames
            .send(EncoderCommand::Frame {
                nv12: buffer,
                timestamp_100ns: buffered_at,
                duration_100ns: duration,
            })
            .is_ok()
        {
            frame_count += 1;
        }
    }
    drop(frames);

    let encoder_failure = encoder_thread.join().ok().flatten();
    if let Some(error) = encoder_failure
        && matches!(reason, VideoFinishReason::Stopped)
    {
        reason = VideoFinishReason::Interrupted(error.message);
    }

    // O último quadro composto vira o pôster do histórico. Sem nenhum quadro não
    // existe imagem honesta a mostrar, e a prévia da biblioteca degrada para o
    // rótulo em vez de uma imagem inventada.
    let poster = (frame_count > 0).then(|| PosterFrame {
        pixels: std::mem::take(&mut composed.pixels),
        width: composed.width,
        height: composed.height,
    });

    Some(VideoRunReport {
        duration_ms: clock.elapsed_ms(),
        frame_count,
        reason,
        poster,
    })
}

#[cfg(test)]
mod pause_tests {
    use super::*;

    /// AC-video-recording-21: duas pausas longas não entram no PTS nem no
    /// relatório usado pelo HUD, pelo resultado e pelo catálogo.
    #[test]
    fn active_clock_joins_recorded_segments_without_paused_wall_time() {
        let start = Instant::now();
        let mut clock = ActiveClock { started: start, paused_total: Duration::ZERO, paused_at: None };
        clock.pause_at(start + Duration::from_secs(5));
        assert_eq!(clock.elapsed_at(start + Duration::from_secs(15)), Duration::from_secs(5));
        clock.resume_at(start + Duration::from_secs(15));
        clock.pause_at(start + Duration::from_secs(18));
        assert_eq!(clock.elapsed_at(start + Duration::from_secs(28)), Duration::from_secs(8));
        clock.resume_at(start + Duration::from_secs(28));
        assert_eq!(clock.elapsed_at(start + Duration::from_secs(33)), Duration::from_secs(13));
    }
}
