use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
        mpsc,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use tauri::{
    App, AppHandle, Emitter, Manager, Runtime, State,
    ipc::{InvokeBody, Request},
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
use tauri_plugin_opener::OpenerExt;

use crate::{
    AppError, AppResult,
    account::{self, AccountRuntime, AccountState},
    autostart::{self, AutostartState},
    assets::{
        self, HotkeySettings, atomic_file,
        catalog::{self, Catalog, CatalogItem, CatalogKind, CatalogVideoMetadata},
        lifecycle,
    },
    capture::{
        self, CaptureAsset,
        geometry::{PhysicalRect, RgbaFrame, validate_selection},
        motion::FrameSignature,
        sequence::{
            MAX_SEQUENCE_DURATION_MS, MAX_SEQUENCE_FRAMES, MAX_SEQUENCE_PROBES,
            SequenceAccumulator, SequenceFinishReason, SequenceOutcome, SequenceProgress,
            SequenceReview, SequenceSession, finish_reason_for_capture_error,
            scheduled_probe_offset,
        },
    },
    clipboard, editor, region_choice, review,
    settings::{self, StorageSettings},
    shell::{
        self, ArmedRecording, CaptureMode, CaptureSelectionContext, CaptureTarget,
        CoordinatorPhase, RECORDING_CANCEL, RECORDING_RUNNING, RECORDING_STOP,
        VIDEO_PAUSE_REQUESTED, VIDEO_RESUME_REQUESTED, RuntimeState,
        set_recording_chrome_visible,
    },
    video::{
        self, AudioControl, AudioSource, AudioSourceState, VideoAsset, VideoFinishReason,
        VideoProgress, VideoResult, VideoRunReport, VideoSession, VideoStatus, VideoTick,
    },
};

/// Limite do preview de hover do histórico. Precisa ser legível o bastante para
/// identificar a captura sem decodificar o PNG original inteiro no webview.
const HISTORY_PREVIEW_MAX_WIDTH: u32 = 720;
const HISTORY_PREVIEW_MAX_HEIGHT: u32 = 480;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeEnvironment {
    kind: &'static str,
    platform: &'static str,
    native_capture_available: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSnapshot {
    phase: CoordinatorPhase,
    active_target: Option<CaptureTarget>,
    has_current_asset: bool,
    has_current_sequence_review: bool,
    has_current_video_result: bool,
    active_mode: Option<CaptureMode>,
    capture_in_flight: bool,
    shortcut_warnings: Vec<String>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegionSelection {
    target_id: String,
    rect: PhysicalRect,
}

#[tauri::command]
pub fn native_environment() -> NativeEnvironment {
    NativeEnvironment {
        kind: "native",
        platform: "windows",
        native_capture_available: cfg!(target_os = "windows"),
    }
}

#[tauri::command]
pub fn show_launcher(app: AppHandle, preferred_mode: String) -> AppResult<()> {
    if preferred_mode != "screenshot" && preferred_mode != "recording" && preferred_mode != "video"
    {
        return Err(AppError::new(
            "invalid_mode",
            "O modo solicitado não é reconhecido.",
            true,
        ));
    }
    shell::show_launcher(&app, &preferred_mode)
}

#[tauri::command]
pub fn hide_launcher(app: AppHandle) -> AppResult<()> {
    shell::hide_launcher(&app)
}

#[tauri::command]
pub fn hide_current_window(window: tauri::WebviewWindow) -> AppResult<()> {
    window.hide()?;
    Ok(())
}

/// A janela principal roda sem decoracao nativa, entao os tres controles e o
/// arrasto da barra passam por aqui. Cada comando age sobre a janela que o
/// chamou: nenhum deles aceita um identificador vindo do webview.
#[tauri::command]
pub fn window_minimize(window: tauri::WebviewWindow) -> AppResult<()> {
    window.minimize()?;
    Ok(())
}

/// Devolve o estado depois da troca para a barra reetiquetar o botao sem ter de
/// perguntar de novo.
#[tauri::command]
pub fn window_toggle_maximize(window: tauri::WebviewWindow) -> AppResult<bool> {
    if window.is_maximized()? {
        window.unmaximize()?;
    } else {
        window.maximize()?;
    }
    Ok(window.is_maximized()?)
}

#[tauri::command]
pub fn window_is_maximized(window: tauri::WebviewWindow) -> AppResult<bool> {
    Ok(window.is_maximized()?)
}

#[tauri::command]
pub fn window_close(window: tauri::WebviewWindow) -> AppResult<()> {
    window.close()?;
    Ok(())
}

/// Move a janela junto com o mouse. O Windows assume o arrasto a partir daqui,
/// entao o encaixe nas bordas (Aero Snap) continua funcionando mesmo sem a barra
/// nativa — o que nao sobrevive e o menu de Snap Layouts do botao maximizar.
#[tauri::command]
pub fn window_start_drag(window: tauri::WebviewWindow) -> AppResult<()> {
    window.start_dragging()?;
    Ok(())
}

#[tauri::command]
pub fn begin_region_capture(app: AppHandle) -> AppResult<CaptureSelectionContext> {
    shell::begin_selection(&app, CaptureMode::Screenshot)
}

#[tauri::command]
pub fn begin_recording(app: AppHandle) -> AppResult<CaptureSelectionContext> {
    shell::begin_selection(&app, CaptureMode::Recording)
}

#[tauri::command]
pub fn begin_video_recording(app: AppHandle) -> AppResult<CaptureSelectionContext> {
    shell::begin_selection(&app, CaptureMode::Video)
}

#[tauri::command]
pub fn active_capture_context(
    state: State<'_, RuntimeState>,
) -> AppResult<Option<CaptureSelectionContext>> {
    state.active_selection()
}

/// Validação comum de Salvar e Copiar: a região pertence à seleção de print
/// ativa, neste display, e a seleção ainda é a operação corrente.
fn screenshot_target_for(
    state: &RuntimeState,
    selection: &RegionSelection,
) -> AppResult<CaptureTarget> {
    let context = state.active_selection()?.ok_or_else(|| {
        AppError::new(
            "capture_state_changed",
            "Não existe uma seleção ativa para concluir.",
            true,
        )
    })?;
    if context.mode != CaptureMode::Screenshot {
        return Err(AppError::new(
            "invalid_mode",
            "A seleção atual foi iniciada para uma gravação.",
            true,
        ));
    }
    let target = context.target;
    if target.id != selection.target_id {
        return Err(AppError::invalid_selection(
            "A região pertence a outro display ou a uma seleção antiga.",
        ));
    }
    validate_selection(selection.rect, target.bounds())?;
    if state.coordinator.phase()? != CoordinatorPhase::Selecting {
        return Err(AppError::new(
            "capture_state_changed",
            "A seleção deixou de ser a operação ativa.",
            true,
        ));
    }
    Ok(target)
}

#[tauri::command]
pub async fn complete_region_capture(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    selection: RegionSelection,
) -> AppResult<CaptureAsset> {
    let target = screenshot_target_for(&state, &selection)?;
    state.begin_capture_commit()?;
    let result = materialize_region_capture(&app, &state, &target, selection.rect).await;
    state.finish_capture_commit()?;
    let asset = match result {
        Ok(asset) => asset,
        Err(error) => {
            let _ = shell::restore_selection_window(&app);
            return Err(error);
        }
    };
    if let Err(error) = record_screenshot(&app, &asset) {
        let _ = fs::remove_file(&asset.path);
        let _ = shell::restore_selection_window(&app);
        return Err(error);
    }
    state.coordinator.complete_review()?;
    state.set_selection_pinned(false);
    state.set_active_selection(None)?;
    state.set_backdrop(None)?;
    state.set_restore_editor(false)?;
    state.set_current_asset(asset.clone())?;
    shell::show_editor(&app)?;
    app.emit_to("editor", "capture-ready", &asset)?;
    Ok(asset)
}

/// Copiar (botão ou Ctrl+C): grava o PNG da região, põe imagem e caminho no
/// clipboard numa só operação, registra o item e fecha a seleção sem o editor
/// (AC-adjustable-selection-08). Se o clipboard recusar, nada permanece e a
/// região continua marcada (AC-adjustable-selection-14).
#[tauri::command]
pub async fn copy_region_capture(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    selection: RegionSelection,
) -> AppResult<CaptureAsset> {
    let target = screenshot_target_for(&state, &selection)?;
    state.begin_capture_commit()?;
    let result = materialize_region_capture(&app, &state, &target, selection.rect).await;
    let asset = match result {
        Ok(asset) => asset,
        Err(error) => {
            state.finish_capture_commit()?;
            let _ = shell::restore_selection_window(&app);
            return Err(error);
        }
    };
    let png_path = PathBuf::from(&asset.path);
    let committed = commit_copied_capture(
        &png_path,
        || {
            let png = fs::read(&png_path)?;
            clipboard::copy_png_and_path(&app, &png, &png_path)
        },
        || record_screenshot(&app, &asset),
    );
    state.finish_capture_commit()?;
    if let Err(error) = committed {
        let _ = shell::restore_selection_window(&app);
        return Err(error);
    }
    state.coordinator.complete_copy()?;
    state.set_selection_pinned(false);
    state.set_active_selection(None)?;
    state.set_backdrop(None)?;
    shell::finish_copied_selection(&app, &target, selection.rect, &asset)?;
    Ok(asset)
}

/// Ordem do Copiar: clipboard primeiro, histórico só depois de ele aceitar.
/// Qualquer falha apaga o PNG recém-gravado, então não sobra arquivo nem item
/// (RULE-adjustable-selection-05).
fn commit_copied_capture(
    png_path: &Path,
    copy: impl FnOnce() -> AppResult<()>,
    record: impl FnOnce() -> AppResult<()>,
) -> AppResult<()> {
    let result = copy().and_then(|()| record());
    if result.is_err() {
        let _ = fs::remove_file(png_path);
    }
    result
}

async fn materialize_region_capture(
    app: &AppHandle,
    state: &RuntimeState,
    target: &CaptureTarget,
    region: PhysicalRect,
) -> AppResult<CaptureAsset> {
    if let Some(window) = app.get_webview_window("capture") {
        window.hide()?;
    }
    // O PNG sai da mesma imagem congelada em que o operador arrastou: o que foi
    // visto é o que foi salvo, inclusive menus e tooltips que já fecharam.
    let backdrop = state.backdrop()?.and_then(|backdrop| {
        let local_region = backdrop.local_region(target, region)?;
        Some((backdrop.frame, local_region))
    });
    let storage = storage_settings(app)?;
    let captures_dir = PathBuf::from(&storage.capture_directory);
    let retention_ms = storage.retention_ms();
    tauri::async_runtime::spawn_blocking(move || {
        let mut asset = match backdrop {
            Some((frame, local_region)) => {
                let cropped = capture::geometry::crop_rgba(&frame, local_region)?;
                capture::store_frame(&captures_dir, &cropped)?
            }
            None => {
                std::thread::sleep(Duration::from_millis(48));
                capture::capture_and_store(&captures_dir, region)?
            }
        };
        asset.expires_at_ms = Some(asset.created_at_ms.saturating_add(retention_ms));
        Ok(asset)
    })
    .await
    .map_err(|_| AppError::capture_unavailable("O worker de captura foi interrompido."))?
}

/// Pixels RGBA da imagem congelada da seleção ativa, para o overlay pintar como
/// fundo. O `id` impede que uma resposta atrasada de outro display seja
/// pintada por cima da seleção atual.
#[tauri::command]
pub fn read_capture_backdrop(
    state: State<'_, RuntimeState>,
    id: u64,
) -> AppResult<tauri::ipc::Response> {
    let backdrop = state
        .backdrop()?
        .filter(|backdrop| backdrop.id == id)
        .ok_or_else(|| {
            AppError::new(
                "capture_state_changed",
                "A imagem da seleção já foi substituída.",
                true,
            )
        })?;
    Ok(tauri::ipc::Response::new(backdrop.frame.pixels.clone()))
}

#[tauri::command]
pub fn cancel_region_capture(app: AppHandle) -> AppResult<()> {
    shell::cancel_selection(&app)
}

/// Região marcada no modo print: o seguidor de cursor deixa de trocar o display
/// (RULE-adjustable-selection-03). Fora de uma seleção ativa não há o que fixar.
#[tauri::command]
pub fn set_selection_pinned(state: State<'_, RuntimeState>, pinned: bool) -> AppResult<()> {
    if pinned && state.coordinator.phase()? != CoordinatorPhase::Selecting {
        return Err(AppError::new(
            "capture_state_changed",
            "A seleção deixou de ser a operação ativa.",
            true,
        ));
    }
    state.set_selection_pinned(pinned);
    Ok(())
}

/// Tab no overlay: leva a seleção ativa para o próximo display na ordem visual.
/// Com um único display a chamada é um no-op que devolve o contexto atual.
#[tauri::command]
pub fn cycle_capture_display(app: AppHandle) -> AppResult<CaptureSelectionContext> {
    shell::cycle_selection_display(&app)
}

/// Soltar o mouse num modo com duração arma a gravação em vez de iniciá-la.
///
/// A região é validada e fixada aqui, a moldura verde aparece e o painel oferece
/// Iniciar. O worker só nasce em `start_armed_recording`, pelo botão, pelo Enter
/// ou pelo mesmo atalho global do modo — o operador prepara a tela primeiro.
///
/// `mode` só vem da barra "Selecionar e escolher" (30 s ou Vídeo); as seleções
/// de 30 s e de Vídeo mandam `None` e armam no próprio modo.
#[tauri::command]
pub fn arm_recording(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    selection: RegionSelection,
    mode: Option<CaptureMode>,
) -> AppResult<ArmedRecording> {
    let context = state.active_selection()?.ok_or_else(|| {
        AppError::new(
            "capture_state_changed",
            "Não existe uma seleção ativa para preparar a gravação.",
            true,
        )
    })?;
    let mode = region_choice::resolve_arm_mode(context.mode, context.choose_mode, mode)?;
    if context.target.id != selection.target_id {
        return Err(AppError::invalid_selection(
            "A região pertence a outro display ou a uma seleção antiga.",
        ));
    }
    validate_selection(selection.rect, context.target.bounds())?;
    // AC-video-recording-17: uma região de lado ímpar grava sem erro; NV12 exige
    // blocos pares e o ajuste sai daqui, não de uma faixa preta no encoder.
    let region = if mode == CaptureMode::Video {
        video::frame::even_region(selection.rect)?
    } else {
        selection.rect
    };
    let armed = ArmedRecording {
        mode,
        target: context.target,
        region,
    };

    state.coordinator.arm_recording()?;
    state.set_armed(Some(armed.clone()))?;
    if context.choose_mode {
        // AC-select-then-choose-08: a imagem congelada só sai depois de a
        // moldura e o painel aparecerem. Se eles falharem, a região volta a
        // ficar marcada sobre ela, com o motivo na barra.
        if let Err(error) = shell::show_armed_surfaces(&app, &armed) {
            shell::return_to_choice(&app);
            return Err(error);
        }
        // O painel já está na tela: liberar a imagem não pode desfazer o armado.
        let _ = state.set_backdrop(None);
    } else {
        // A imagem congelada só servia para escolher a região; daqui em diante a
        // tela fica livre e viva.
        state.set_backdrop(None)?;
        if let Err(error) = shell::show_armed_surfaces(&app, &armed) {
            let _ = shell::cancel_selection(&app);
            return Err(error);
        }
    }
    app.emit("recording-armed", &armed)?;
    Ok(armed)
}

#[tauri::command]
pub fn active_armed_recording(
    state: State<'_, RuntimeState>,
) -> AppResult<Option<ArmedRecording>> {
    if state.coordinator.phase()? != CoordinatorPhase::Armed {
        return Ok(None);
    }
    state.armed()
}

#[tauri::command]
pub async fn start_armed_recording(app: AppHandle) -> AppResult<()> {
    start_armed(&app).await
}

/// Início pelo atalho global: não há promessa esperando a resposta, então o
/// motivo de uma falha vai ao painel por evento.
pub fn spawn_start_armed(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        if let Err(error) = start_armed(&app).await {
            let _ = app.emit("recording-start-failed", &error);
        }
    });
}

pub async fn start_armed(app: &AppHandle) -> AppResult<()> {
    let state = app.state::<RuntimeState>();
    if state.coordinator.phase()? != CoordinatorPhase::Armed {
        return Err(AppError::new(
            "recording_not_armed",
            "Nenhuma região está pronta para gravar.",
            true,
        ));
    }
    let armed = state.take_armed()?.ok_or_else(|| {
        AppError::new(
            "recording_not_armed",
            "A gravação já está sendo iniciada.",
            true,
        )
    })?;
    // A região já saiu de `armed`: um `?` aqui a perderia e deixaria o painel
    // sem Iniciar possível. O evento só antecipa o "Iniciando…" no painel.
    let _ = app.emit("recording-starting", &armed);
    let started = match armed.mode {
        CaptureMode::Recording => start_sequence(app, &armed).map(|_| ()),
        CaptureMode::Video => start_video(app, &armed).await.map(|_| ()),
        CaptureMode::Screenshot => Err(AppError::new(
            "invalid_mode",
            "Screenshots não têm gravação para iniciar.",
            true,
        )),
    };
    if started.is_err() && state.coordinator.phase()? == CoordinatorPhase::Armed {
        // A região continua armada: o operador tenta de novo ou cancela.
        state.set_armed(Some(armed))?;
    }
    started
}

fn start_sequence(app: &AppHandle, armed: &ArmedRecording) -> AppResult<SequenceSession> {
    let state = app.state::<RuntimeState>();
    // Tudo que pode falhar vem antes de a sessão existir: depois dela, só a
    // troca de superfícies ainda devolve a região armada.
    let storage = storage_settings(app)?;
    // AC-video-recording-25: a sessão nasce no Iniciar, então a janela de 30 s
    // e o primeiro PNG contam a partir dele, não de quando a região foi armada.
    let session = SequenceSession::new(armed.target.id.clone(), armed.region, now_ms()?);
    let control = Arc::new(AtomicU8::new(RECORDING_RUNNING));
    state.coordinator.start_recording()?;
    if let Err(error) = state.begin_sequence(session.clone(), Arc::clone(&control)) {
        let _ = state.coordinator.return_to_armed();
        return Err(error);
    }
    if let Err(error) = shell::show_recording_surfaces(app, &armed.target, armed.region) {
        let _ = state.clear_sequence();
        let _ = state.coordinator.return_to_armed();
        let _ = shell::show_armed_surfaces(app, armed);
        return Err(error);
    }

    // A sessão já existe e o worker nasce em seguida: um evento perdido não
    // pode fazer o painel anunciar falha de uma gravação que está rodando.
    let _ = app.emit_to("recording", "sequence-started", &session);
    spawn_sequence_worker(
        app.clone(),
        session.clone(),
        armed.region,
        Arc::clone(&control),
        &storage,
    );
    Ok(session)
}

#[tauri::command]
pub fn stop_sequence_recording(state: State<'_, RuntimeState>) -> AppResult<()> {
    state.signal_sequence(RECORDING_STOP)
}

#[tauri::command]
pub fn cancel_sequence_recording(state: State<'_, RuntimeState>) -> AppResult<()> {
    state.signal_sequence(RECORDING_CANCEL)
}

#[tauri::command]
pub fn active_sequence_session(
    state: State<'_, RuntimeState>,
) -> AppResult<Option<SequenceSession>> {
    state.active_sequence()
}

#[tauri::command]
pub fn current_sequence_review(
    state: State<'_, RuntimeState>,
) -> AppResult<Option<SequenceReview>> {
    state.current_sequence_review()
}

#[tauri::command]
pub fn read_sequence_frame_preview(
    _app: AppHandle,
    state: State<'_, RuntimeState>,
    frame_id: String,
) -> AppResult<tauri::ipc::Response> {
    let review = state.current_sequence_review()?.ok_or_else(|| {
        AppError::file_unavailable("Não existe uma sequência atual para revisar.")
    })?;
    let frame = review
        .frames
        .iter()
        .find(|frame| frame.id == frame_id)
        .ok_or_else(|| AppError::file_unavailable("O frame não pertence à revisão atual."))?;
    let expected = PathBuf::from(&frame.asset.path);
    let managed = assets::validate_exact_png(&expected, &frame.asset.path)?;
    let png = fs::read(managed)?;
    let preview = editor::make_preview_png(&png, 480, 320)?;
    Ok(tauri::ipc::Response::new(preview))
}

#[tauri::command]
pub fn set_sequence_frame_removed(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    frame_id: String,
    removed: bool,
) -> AppResult<SequenceReview> {
    let mut review = state.current_sequence_review()?.ok_or_else(|| {
        AppError::file_unavailable("Não existe uma sequência atual para revisar.")
    })?;
    review.set_removed(&frame_id, removed)?;
    record_sequence(&app, &review)?;
    state.set_current_sequence_review(review.clone())?;
    Ok(review)
}

#[tauri::command]
pub fn copy_selected_frame_paths(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    frame_ids: Vec<String>,
) -> AppResult<SequenceReview> {
    let current = state.current_sequence_review()?.ok_or_else(|| {
        AppError::file_unavailable("Não existe uma sequência atual para revisar.")
    })?;
    let prepared = review::prepare_selected_paths(&current, &frame_ids, Path::new("."), now_ms()?)?;
    let directory = catalog_directory(&app)?;
    let previous = catalog::load(&directory)?;
    let mut next = previous.clone();
    upsert_sequence(&mut next, &prepared.updated_review)?;
    catalog::persist_then_external(&directory, &previous, &next, || {
        clipboard::copy_paths(&app, &prepared.paths)
    })?;
    state.set_current_sequence_review(prepared.updated_review.clone())?;
    Ok(prepared.updated_review)
}

#[tauri::command]
pub fn activate_sequence_frame(
    state: State<'_, RuntimeState>,
    frame_id: String,
) -> AppResult<CaptureAsset> {
    let review = state.current_sequence_review()?.ok_or_else(|| {
        AppError::file_unavailable("Não existe uma sequência atual para revisar.")
    })?;
    let asset = review
        .frames
        .iter()
        .find(|frame| frame.id == frame_id && !frame.removed)
        .map(|frame| frame.asset.clone())
        .ok_or_else(|| AppError::file_unavailable("O frame não está disponível para edição."))?;
    state.set_current_asset_preserving_review(asset.clone())?;
    Ok(asset)
}

/// Inicia a gravação de vídeo de uma região armada.
///
/// É `async` de propósito. A preparação — device D3D11, duplicação persistente e
/// sink writer — acontece nas threads da gravação e este início espera o
/// veredito delas: é isso que faz "esta máquina não oferece o encoder" chegar
/// como mensagem, com a região ainda armada e nenhum arquivo em disco
/// (BR-video-recording-01). Um comando síncrono bloquearia a thread principal
/// nesse intervalo.
async fn start_video(app: &AppHandle, armed: &ArmedRecording) -> AppResult<VideoSession> {
    let state = app.state::<RuntimeState>();
    let region = armed.region;
    let storage = storage_settings(app)?;
    let captures_dir = PathBuf::from(&storage.capture_directory);
    let retention_ms = storage.retention_ms();
    let (asset_id, path, created_at_ms) = video::reserve_video_file(&captures_dir)?;

    let session = VideoSession::new(
        armed.target.id.clone(),
        region,
        created_at_ms,
        assets::user_visible_path(&path),
    );
    let control = Arc::new(AtomicU8::new(RECORDING_RUNNING));
    let audio_control = Arc::new(AudioControl::default());
    state.coordinator.start_recording()?;
    if let Err(error) =
        state.begin_video(session.clone(), Arc::clone(&control), Arc::clone(&audio_control))
    {
        let _ = state.coordinator.return_to_armed();
        let _ = fs::remove_file(&path);
        return Err(error);
    }

    // BR-video-recording-11: o item entra no catálogo **antes do primeiro byte**.
    // Se a máquina cair no meio, é isto que faz o parcial aparecer no histórico
    // ao reabrir, em vez de virar um arquivo órfão que nada mais enxerga.
    // Best-effort de propósito: uma falha ao gravar o snapshot não pode custar a
    // gravação ao operador, e `finalize_video` reescreve o item de qualquer jeito.
    let catalog_asset = video_capture_asset(
        &asset_id,
        &assets::user_visible_path(&path),
        region,
        created_at_ms,
        retention_ms,
    );
    let _ = record_video(
        app,
        &catalog_asset,
        CatalogVideoMetadata {
            region,
            duration_ms: 0,
            size_bytes: 0,
            status: VideoStatus::Recording,
            failure: None,
            audio_sources: Vec::new(),
        },
    );

    // RULE-video-recording-07: a interface do app sai da captura antes do
    // primeiro frame, não a cada frame — a gravação é contínua.
    let chrome_excluded = shell::exclude_chrome_from_capture(app, &["capture", "recording"]);

    let (ready_sender, ready_receiver) = mpsc::sync_channel::<AppResult<()>>(1);
    let worker_app = app.clone();
    let worker_session = session.clone();
    let worker_path = path.clone();
    let worker_control = Arc::clone(&control);
    let worker_audio = Arc::clone(&audio_control);
    let spawned = std::thread::Builder::new()
        .name("aioson-video-capture".to_string())
        .spawn(move || {
            let progress_app = worker_app.clone();
            let progress_session = worker_session.id.clone();
            let progress_audio = Arc::clone(&worker_audio);
            let report = video::session::run(
                region,
                &worker_path,
                &worker_control,
                &worker_audio,
                &ready_sender,
                &move |tick: VideoTick| {
                    let progress = VideoProgress {
                        session_id: progress_session.clone(),
                        elapsed_ms: tick.elapsed_ms,
                        bytes_written: tick.bytes_written,
                        disk_warning: tick.disk_warning,
                        phase: tick.phase,
                        audio_sources: progress_audio.snapshot(),
                    };
                    let _ = progress_app.emit_to("recording", "video-progress", &progress);
                },
            );
            // `None` significa que a preparação falhou: quem responde ao usuário
            // é o comando, e nenhuma janela de gravação chegou a aparecer.
            if let Some(report) = report {
                let _ = finalize_video(
                    &worker_app,
                    worker_session,
                    worker_path,
                    asset_id,
                    report,
                    retention_ms,
                    &worker_audio,
                );
            }
        });

    let abandoned_item = catalog_asset.id.clone();
    let abandon = |state: &RuntimeState, error: AppError| -> AppError {
        let _ = state.clear_video();
        let _ = state.coordinator.return_to_armed();
        // A gravação não chegou a produzir arquivo; o item reservado sai junto.
        forget_video(app, &abandoned_item);
        // A região continua armada e o painel mostra o motivo, em vez de a
        // seleção inteira sumir junto com a mensagem.
        let _ = shell::show_armed_surfaces(app, armed);
        error
    };
    // Com o worker vivo e já sinalizado para cancelar, é o `finalize_video` dele
    // que fecha a sessão; a região não pode voltar a ficar armada por baixo.
    let teardown = |state: &RuntimeState, error: AppError| -> AppError {
        let _ = state.clear_video();
        let _ = state.coordinator.cancel_recording();
        let _ = state.set_active_selection(None);
        forget_video(app, &abandoned_item);
        let _ = shell::hide_recording_surfaces(app);
        if state.take_restore_editor().unwrap_or(false) {
            let _ = shell::show_editor(app);
        }
        error
    };

    if spawned.is_err() {
        let _ = fs::remove_file(&path);
        return Err(abandon(
            &state,
            AppError::internal("A thread de gravação de vídeo não pôde ser criada."),
        ));
    }

    let ready = tauri::async_runtime::spawn_blocking(move || {
        ready_receiver.recv_timeout(Duration::from_secs(30))
    })
    .await;
    match ready {
        Ok(Ok(Ok(()))) => {}
        Ok(Ok(Err(error))) => return Err(abandon(&state, error)),
        Err(_) => {
            let _ = state.signal_video(RECORDING_CANCEL);
            return Err(teardown(
                &state,
                AppError::internal("O worker de gravação foi interrompido."),
            ));
        }
        Ok(Err(_)) => {
            let _ = state.signal_video(RECORDING_CANCEL);
            return Err(teardown(
                &state,
                AppError::capture_unavailable("A gravação de vídeo não iniciou a tempo."),
            ));
        }
    }

    if let Err(error) = shell::show_video_surfaces(app, chrome_excluded, &armed.target, region) {
        let _ = state.signal_video(RECORDING_CANCEL);
        return Err(teardown(&state, error));
    }
    // A gravação já está rodando: um evento perdido não pode fazer o painel
    // anunciar falha de uma sessão que o atalho ainda consegue parar.
    let _ = app.emit_to("capture", "video-started", &session);
    let _ = app.emit_to("recording", "video-started", &session);
    Ok(session)
}

#[tauri::command]
pub fn stop_video_recording(state: State<'_, RuntimeState>) -> AppResult<()> {
    state.signal_video(RECORDING_STOP)
}

#[tauri::command]
pub fn pause_video_recording(state: State<'_, RuntimeState>) -> AppResult<()> {
    state.signal_video(VIDEO_PAUSE_REQUESTED)
}

#[tauri::command]
pub fn resume_video_recording(state: State<'_, RuntimeState>) -> AppResult<()> {
    state.signal_video(VIDEO_RESUME_REQUESTED)
}

#[tauri::command]
pub fn cancel_video_recording(state: State<'_, RuntimeState>) -> AppResult<()> {
    state.signal_video(RECORDING_CANCEL)
}

/// BR-video-recording-04: silenciar uma fonte tira só ela do arquivo, a partir
/// daquele ponto, sem interromper a gravação.
#[tauri::command]
pub fn set_video_audio_muted(
    state: State<'_, RuntimeState>,
    source: AudioSource,
    muted: bool,
) -> AppResult<Vec<AudioSourceState>> {
    let control = state.video_audio()?.ok_or_else(|| {
        AppError::new(
            "recording_not_active",
            "Não existe uma gravação de vídeo ativa.",
            true,
        )
    })?;
    control.set_muted(source, muted);
    Ok(control.snapshot())
}

#[tauri::command]
pub fn video_audio_sources(state: State<'_, RuntimeState>) -> AppResult<Vec<AudioSourceState>> {
    Ok(state
        .video_audio()?
        .map(|control| control.snapshot())
        .unwrap_or_default())
}

#[tauri::command]
pub fn active_video_session(state: State<'_, RuntimeState>) -> AppResult<Option<VideoSession>> {
    state.active_video()
}

#[tauri::command]
pub fn current_video_result(state: State<'_, RuntimeState>) -> AppResult<Option<VideoResult>> {
    state.current_video_result()
}

fn require_current_video(state: &RuntimeState, path: &str) -> AppResult<VideoResult> {
    state
        .current_video_result()?
        .filter(|result| result.asset.path == path)
        .ok_or_else(|| AppError::file_unavailable("O vídeo atual não corresponde ao path."))
}

/// AC-video-recording-08: o path do vídeo é copiado no mesmo formato entre aspas
/// que os PNGs usam, pelo mesmo gesto.
#[tauri::command]
pub fn copy_video_path(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    path: String,
) -> AppResult<VideoAsset> {
    let current = require_current_video(&state, &path)?;
    let expected = PathBuf::from(&current.asset.path);
    let managed = assets::validate_exact_video(&expected, &path)?;
    clipboard::copy_path(&app, &managed)?;
    Ok(current.asset)
}

#[tauri::command]
pub fn open_video_folder(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    path: String,
) -> AppResult<()> {
    let current = require_current_video(&state, &path)?;
    let expected = PathBuf::from(&current.asset.path);
    let managed = assets::validate_exact_video(&expected, &path)?;
    app.opener().reveal_item_in_dir(managed).map_err(|_| {
        AppError::new(
            "explorer_unavailable",
            "O Explorer não abriu a pasta.",
            true,
        )
    })
}

/// Encerra a sessão de vídeo e leva o resultado à janela principal.
///
/// Espelha `finalize_sequence`, com uma diferença que vem do contêiner: aqui o
/// arquivo já está no disco e reproduzível. Cancelar apaga
/// (RULE-video-recording-05); qualquer outro fim entrega o gravado junto do
/// motivo (RULE-video-recording-04).
fn finalize_video<R: Runtime>(
    app: &AppHandle<R>,
    session: VideoSession,
    path: PathBuf,
    asset_id: String,
    report: VideoRunReport,
    retention_ms: u64,
    audio_control: &AudioControl,
) -> AppResult<()> {
    let state = app.state::<RuntimeState>();
    let _ = app.emit_to("recording", "video-finished", serde_json::json!({}));
    shell::hide_recording_surfaces(app)?;
    state.clear_video()?;
    state.set_active_selection(None)?;

    if report.reason == VideoFinishReason::Cancelled {
        let _ = fs::remove_file(&path);
        forget_video(app, &asset_id);
        state.coordinator.cancel_recording()?;
        if state.take_restore_editor()? {
            shell::show_editor(app)?;
        }
        return Ok(());
    }

    let (status, failure) = video::classify_finish(&report.reason, report.frame_count);
    if status == VideoStatus::Empty {
        // Sem uma única imagem não existe vídeo para entregar; fica só o motivo.
        let _ = fs::remove_file(&path);
        forget_video(app, &asset_id);
    } else {
        write_video_poster(&path, report.poster.as_ref());
    }
    let size_bytes = fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    let asset = video_capture_asset(
        &asset_id,
        &assets::user_visible_path(&path),
        session.region,
        session.started_at_ms,
        retention_ms,
    );
    let mut result = VideoResult {
        session_id: session.id,
        asset: VideoAsset {
            id: asset.id.clone(),
            path: asset.path.clone(),
            width: asset.width,
            height: asset.height,
            duration_ms: report.duration_ms,
            size_bytes,
            kept: asset.kept,
            created_at_ms: asset.created_at_ms,
            expires_at_ms: asset.expires_at_ms,
        },
        status,
        failure: failure.clone(),
    };
    if status != VideoStatus::Empty
        && let Err(error) = record_video(
            app,
            &asset,
            CatalogVideoMetadata {
                region: session.region,
                duration_ms: report.duration_ms,
                size_bytes,
                status,
                failure,
                audio_sources: audio_control.recorded_labels(),
            },
        )
    {
        // O arquivo é o que importa; o histórico é recuperável. O operador
        // recebe o vídeo e o motivo, não uma falha que apaga o trabalho.
        result.failure = Some(video::VideoFailure {
            code: error.code,
            message: format!(
                "O vídeo foi preservado, mas o histórico não foi atualizado: {}",
                error.message
            ),
            recoverable: true,
        });
    }
    state.coordinator.finish_recording()?;
    state.set_restore_editor(false)?;
    state.set_current_video_result(result.clone())?;
    shell::show_editor(app)?;
    app.emit_to("editor", "video-ready", &result)?;
    Ok(())
}

/// Grava o pôster ao lado do vídeo. É o que a prévia do histórico mostra; sem
/// ele o painel ficaria vazio para todo item de vídeo (AC-video-recording-11).
/// Falhar aqui nunca custa o vídeo: a biblioteca degrada para o rótulo.
fn write_video_poster(path: &Path, poster: Option<&video::PosterFrame>) {
    let Some(poster) = poster else {
        return;
    };
    let Some(target) = video::poster_path(path) else {
        return;
    };
    let (Some(parent), Some(filename)) = (
        target.parent(),
        target.file_name().and_then(|value| value.to_str()),
    ) else {
        return;
    };
    // BGRA do compositor para RGBA do encoder PNG: só a troca de canais.
    let mut pixels = poster.pixels.clone();
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    let frame = RgbaFrame {
        pixels,
        width: poster.width,
        height: poster.height,
    };
    if let Ok(png) = capture::encode_png(&frame) {
        let _ = atomic_file::write_new_png(parent, filename, &png);
    }
}

fn spawn_sequence_worker(
    app: AppHandle,
    session: SequenceSession,
    region: PhysicalRect,
    control: Arc<AtomicU8>,
    storage: &StorageSettings,
) {
    let captures_root = PathBuf::from(&storage.capture_directory);
    let retention_ms = storage.retention_ms();
    let sequence_dir = captures_root.join(format!("sequence-{}", session.id));
    let worker_app = app.clone();
    let fallback_session = session.clone();
    tauri::async_runtime::spawn(async move {
        let worker_sequence_dir = sequence_dir.clone();
        let outcome = tauri::async_runtime::spawn_blocking(move || {
            run_sequence_worker(
                &worker_app,
                session,
                region,
                &worker_sequence_dir,
                &control,
                retention_ms,
            )
        })
        .await
        .unwrap_or_else(|_| {
            SequenceAccumulator::new(fallback_session).finish(
                SequenceFinishReason::Interrupted(
                    "O worker de gravação foi interrompido.".to_string(),
                ),
                0,
            )
        });
        let _ = finalize_sequence(&app, outcome, &sequence_dir);
    });
}

fn run_sequence_worker<R: Runtime>(
    app: &AppHandle<R>,
    session: SequenceSession,
    region: PhysicalRect,
    sequence_dir: &Path,
    control: &AtomicU8,
    retention_ms: u64,
) -> SequenceOutcome {
    let started = Instant::now();
    let mut accumulator = SequenceAccumulator::new(session.clone());
    let mut last_trigger: Option<FrameSignature> = None;
    // Com o HUD fora da captura ele pode ficar parado na tela a gravação inteira.
    let chrome_excluded = shell::exclude_chrome_from_capture(app, &["capture", "recording"]);

    for probe_index in 0..MAX_SEQUENCE_PROBES {
        let scheduled_offset = scheduled_probe_offset(probe_index).unwrap_or(0);
        let deadline = started + Duration::from_millis(scheduled_offset);
        let signal = wait_until(deadline, control);
        if signal == RECORDING_CANCEL {
            return accumulator.finish(SequenceFinishReason::Cancelled, elapsed_ms(started));
        }
        if signal == RECORDING_STOP {
            return accumulator.finish(SequenceFinishReason::Stopped, elapsed_ms(started));
        }

        match sequence_target_available(app, &session) {
            Ok(true) => {}
            Ok(false) => {
                return accumulator.finish(
                    SequenceFinishReason::TargetLost(
                        "O display selecionado foi desconectado ou mudou durante a gravação."
                            .to_string(),
                    ),
                    elapsed_ms(started),
                );
            }
            Err(error) => {
                return accumulator.finish(
                    SequenceFinishReason::Interrupted(error.message),
                    elapsed_ms(started),
                );
            }
        }

        if !chrome_excluded {
            set_recording_chrome_visible(app, false);
            std::thread::sleep(Duration::from_millis(48));
        }
        if elapsed_ms(started) >= MAX_SEQUENCE_DURATION_MS {
            set_recording_chrome_visible(app, true);
            return accumulator.finish(SequenceFinishReason::LimitReached, elapsed_ms(started));
        }
        let signal_before_capture = control.load(Ordering::SeqCst);
        if signal_before_capture != RECORDING_RUNNING {
            if signal_before_capture != RECORDING_CANCEL {
                set_recording_chrome_visible(app, true);
            }
            let reason = if signal_before_capture == RECORDING_CANCEL {
                SequenceFinishReason::Cancelled
            } else {
                SequenceFinishReason::Stopped
            };
            return accumulator.finish(reason, elapsed_ms(started));
        }

        // A sondagem fica em memória: sem mudança na tela, nenhum PNG é criado.
        let probed = capture::capture_frame(region);
        let signal_after_capture = control.load(Ordering::SeqCst);
        if !chrome_excluded && signal_after_capture != RECORDING_CANCEL {
            set_recording_chrome_visible(app, true);
        }

        let frame = match probed {
            Ok(frame) => frame,
            Err(error) => {
                return accumulator
                    .finish(finish_reason_for_capture_error(&error), elapsed_ms(started));
            }
        };
        let signature = FrameSignature::from_frame(&frame);
        // Compara com a sondagem que provocou a última gravação, não com a sondagem
        // anterior: mudança lenta e contínua acumula em vez de passar despercebida.
        // Todas as assinaturas vêm do mesmo tipo de frame, então o HUD visível no modo
        // de fallback não cria diferença falsa.
        let changed = last_trigger
            .as_ref()
            .is_none_or(|previous| signature.differs_from(previous));

        if changed {
            let offset_ms = elapsed_ms(started);
            // Sem exclusão de captura o HUD sairia na foto: esconde só agora, uma vez
            // por mudança, em vez de a cada sondagem.
            let clean = if chrome_excluded {
                frame
            } else {
                set_recording_chrome_visible(app, false);
                std::thread::sleep(Duration::from_millis(48));
                let recaptured = capture::capture_frame(region);
                if control.load(Ordering::SeqCst) != RECORDING_CANCEL {
                    set_recording_chrome_visible(app, true);
                }
                match recaptured {
                    Ok(clean) => clean,
                    Err(error) => {
                        return accumulator
                            .finish(finish_reason_for_capture_error(&error), elapsed_ms(started));
                    }
                }
            };
            let asset = match capture::store_frame(sequence_dir, &clean) {
                Ok(mut asset) => {
                    asset.expires_at_ms = Some(asset.created_at_ms.saturating_add(retention_ms));
                    asset
                }
                Err(error) => {
                    return accumulator
                        .finish(finish_reason_for_capture_error(&error), elapsed_ms(started));
                }
            };
            if let Err(error) = accumulator.record(asset.clone(), offset_ms) {
                remove_generated_asset(sequence_dir, &asset);
                return accumulator.finish(
                    SequenceFinishReason::Interrupted(error.message),
                    elapsed_ms(started),
                );
            }
            last_trigger = Some(signature);
        }

        let progress = SequenceProgress {
            session_id: session.id.clone(),
            elapsed_ms: elapsed_ms(started).min(session.duration_limit_ms),
            frame_count: accumulator.frame_count(),
        };
        let _ = app.emit_to("recording", "sequence-progress", &progress);

        if signal_after_capture == RECORDING_CANCEL {
            return accumulator.finish(SequenceFinishReason::Cancelled, elapsed_ms(started));
        }
        if signal_after_capture == RECORDING_STOP {
            return accumulator.finish(SequenceFinishReason::Stopped, elapsed_ms(started));
        }
        if accumulator.frame_count() >= MAX_SEQUENCE_FRAMES {
            return accumulator.finish(SequenceFinishReason::LimitReached, elapsed_ms(started));
        }
    }

    accumulator.finish(SequenceFinishReason::LimitReached, elapsed_ms(started))
}

fn sequence_target_available<R: Runtime>(
    app: &AppHandle<R>,
    session: &SequenceSession,
) -> AppResult<bool> {
    let monitors = app
        .available_monitors()
        .map_err(|_| AppError::capture_unavailable("O Windows não informou os displays ativos."))?;
    Ok(monitors.into_iter().any(|monitor| {
        let position = monitor.position();
        let size = monitor.size();
        let name = monitor
            .name()
            .cloned()
            .unwrap_or_else(|| "Display".to_string());
        let id = format!(
            "{}:{}:{}:{}x{}",
            name, position.x, position.y, size.width, size.height
        );
        id == session.target_id
            && PhysicalRect {
                x: position.x,
                y: position.y,
                width: size.width,
                height: size.height,
            }
            .contains(session.region)
    }))
}

fn wait_until(deadline: Instant, control: &AtomicU8) -> u8 {
    loop {
        let signal = control.load(Ordering::SeqCst);
        if signal != RECORDING_RUNNING || Instant::now() >= deadline {
            return signal;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        std::thread::sleep(remaining.min(Duration::from_millis(25)));
    }
}

fn elapsed_ms(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

fn finalize_sequence<R: Runtime>(
    app: &AppHandle<R>,
    outcome: SequenceOutcome,
    sequence_dir: &Path,
) -> AppResult<()> {
    let state = app.state::<RuntimeState>();
    let _ = app.emit_to("recording", "sequence-finished", serde_json::json!({}));
    shell::hide_recording_surfaces(app)?;
    state.clear_sequence()?;
    state.set_active_selection(None)?;

    match outcome {
        SequenceOutcome::Cancelled(generated_assets) => {
            for asset in &generated_assets {
                remove_generated_asset(sequence_dir, asset);
            }
            let _ = fs::remove_dir(sequence_dir);
            state.coordinator.cancel_recording()?;
            if state.take_restore_editor()? {
                shell::show_editor(app)?;
            }
        }
        SequenceOutcome::Review(mut review) => {
            if let Err(error) = record_sequence(app, &review) {
                review.status = crate::capture::sequence::SequenceReviewStatus::Partial;
                review.failure = Some(crate::capture::sequence::SequenceFailure {
                    code: error.code,
                    message: format!(
                        "Os PNGs foram preservados, mas o histórico não foi atualizado: {}",
                        error.message
                    ),
                    recoverable: true,
                });
            }
            state.coordinator.finish_recording()?;
            state.set_restore_editor(false)?;
            state.set_current_sequence_review(review.clone())?;
            shell::show_editor(app)?;
            app.emit_to("editor", "sequence-ready", &review)?;
        }
    }
    Ok(())
}

fn remove_generated_asset(sequence_dir: &Path, asset: &CaptureAsset) {
    let path = PathBuf::from(&asset.path);
    let Ok(canonical_dir) = sequence_dir.canonicalize() else {
        return;
    };
    let Ok(canonical_path) = path.canonicalize() else {
        return;
    };
    if canonical_path.starts_with(canonical_dir) {
        let _ = fs::remove_file(canonical_path);
    }
}

fn now_ms() -> AppResult<u64> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| AppError::internal("O relógio do sistema retornou uma data inválida."))?;
    u64::try_from(duration.as_millis())
        .map_err(|_| AppError::internal("O relógio do sistema excedeu o limite suportado."))
}

#[tauri::command]
pub fn current_asset(state: State<'_, RuntimeState>) -> AppResult<Option<CaptureAsset>> {
    state.current_asset()
}

#[tauri::command]
pub fn read_asset_preview(
    _app: AppHandle,
    state: State<'_, RuntimeState>,
    path: String,
) -> AppResult<tauri::ipc::Response> {
    let current = require_current_asset(&state, &path)?;
    let expected = PathBuf::from(&current.path);
    let managed = assets::validate_exact_png(&expected, &path)?;
    let png = fs::read(managed)?;
    Ok(tauri::ipc::Response::new(png))
}

#[tauri::command]
pub fn save_edited_asset(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    request: Request<'_>,
) -> AppResult<CaptureAsset> {
    let asset_id = request
        .headers()
        .get("x-aioson-asset-id")
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.is_empty() && value.len() <= 64)
        .ok_or_else(|| {
            AppError::new(
                "invalid_edit",
                "O editor não identificou a captura que deve ser salva.",
                true,
            )
        })?;
    let bytes = match request.body() {
        InvokeBody::Raw(bytes) => bytes.as_slice(),
        InvokeBody::Json(_) => {
            return Err(AppError::new(
                "invalid_edit",
                "A edição precisa ser enviada como PNG binário.",
                true,
            ));
        }
    };
    let mut asset = editor::require_asset_by_id(state.current_asset()?, asset_id)?;
    // O recorte muda as dimensões da captura: o editor declara as novas nos
    // headers e o PNG precisa bater exatamente com elas (verificado no persist).
    let width = parse_dimension_header(header_value(&request, "x-aioson-edit-width"))?
        .unwrap_or(asset.width);
    let height = parse_dimension_header(header_value(&request, "x-aioson-edit-height"))?
        .unwrap_or(asset.height);
    let expected = PathBuf::from(&asset.path);
    let managed = assets::validate_exact_png(&expected, &asset.path)?;
    editor::persist_flattened_png(&managed, bytes, width, height)?;
    asset.width = width;
    asset.height = height;
    state.update_current_asset(asset.clone(), true)?;
    update_catalog_asset(&app, &asset, true)?;
    Ok(asset)
}

fn header_value<'request>(request: &'request Request<'_>, name: &str) -> Option<&'request str> {
    request.headers().get(name).and_then(|value| value.to_str().ok())
}

/// Dimensão declarada pelo editor: ausente é válido (dims atuais do asset);
/// presente precisa ser um inteiro positivo.
fn parse_dimension_header(value: Option<&str>) -> AppResult<Option<u32>> {
    let Some(raw) = value else {
        return Ok(None);
    };
    raw.parse::<u32>()
        .ok()
        .filter(|parsed| *parsed > 0)
        .map(Some)
        .ok_or_else(|| {
            AppError::new(
                "invalid_edit",
                "As dimensões declaradas pelo editor são inválidas.",
                true,
            )
        })
}

fn app_local_data<R: Runtime>(app: &AppHandle<R>) -> AppResult<PathBuf> {
    app.path().app_local_data_dir().map_err(|_| {
        AppError::file_unavailable("O diretório local do aplicativo não está disponível.")
    })
}

fn storage_defaults<R: Runtime>(app: &AppHandle<R>) -> AppResult<StorageSettings> {
    let app_local_data = app_local_data(app)?;
    let captures = assets::captures_directory(&app_local_data);
    let permanent = app
        .path()
        .document_dir()
        .unwrap_or_else(|_| app_local_data.join("permanent"))
        .join("Aioson Capture");
    Ok(StorageSettings::defaults(&captures, &permanent))
}

fn storage_settings<R: Runtime>(app: &AppHandle<R>) -> AppResult<StorageSettings> {
    let app_local_data = app_local_data(app)?;
    settings::load(
        &settings::settings_directory(&app_local_data),
        storage_defaults(app)?,
    )
}

fn catalog_directory<R: Runtime>(app: &AppHandle<R>) -> AppResult<PathBuf> {
    Ok(catalog::catalog_directory(&app_local_data(app)?))
}

fn mutate_catalog<R: Runtime, T>(
    app: &AppHandle<R>,
    mutate: impl FnOnce(&mut Catalog) -> AppResult<T>,
) -> AppResult<T> {
    let directory = catalog_directory(app)?;
    let mut current = catalog::load(&directory)?;
    let result = mutate(&mut current)?;
    catalog::persist(&directory, &current)?;
    Ok(result)
}

fn record_screenshot<R: Runtime>(app: &AppHandle<R>, asset: &CaptureAsset) -> AppResult<()> {
    mutate_catalog(app, |catalog| upsert_screenshot(catalog, asset))
}

fn record_sequence<R: Runtime>(app: &AppHandle<R>, review: &SequenceReview) -> AppResult<()> {
    if review.frames.is_empty() {
        return Ok(());
    }
    mutate_catalog(app, |catalog| upsert_sequence(catalog, review))
}

fn preserve_item_state(item: &mut CatalogItem, existing: Option<&CatalogItem>) {
    if let Some(existing) = existing {
        item.trashed_at_ms = existing.trashed_at_ms;
        item.pending_delete = existing.pending_delete;
        item.permanent_paths.clone_from(&existing.permanent_paths);
    }
}

fn upsert_screenshot(catalog: &mut Catalog, asset: &CaptureAsset) -> AppResult<()> {
    let mut item = CatalogItem::screenshot(asset);
    let item_id = item.id.clone();
    preserve_item_state(
        &mut item,
        catalog.items.iter().find(|entry| entry.id == item_id),
    );
    catalog.upsert(item);
    Ok(())
}

fn upsert_sequence(catalog: &mut Catalog, review: &SequenceReview) -> AppResult<()> {
    let mut item = CatalogItem::sequence(review);
    let item_id = item.id.clone();
    preserve_item_state(
        &mut item,
        catalog.items.iter().find(|entry| entry.id == item_id),
    );
    catalog.upsert(item);
    Ok(())
}

/// O `.mp4` visto como ativo gerenciado. É o mesmo `CaptureAsset` dos PNGs de
/// propósito: retenção, keep, lixeira e cópia de path continuam sendo o código
/// que já existe, e o vídeo não ganha uma política própria
/// (RULE-video-recording-06).
fn video_capture_asset(
    asset_id: &str,
    path: &str,
    region: PhysicalRect,
    created_at_ms: u64,
    retention_ms: u64,
) -> CaptureAsset {
    CaptureAsset {
        id: asset_id.to_string(),
        path: path.to_string(),
        width: region.width,
        height: region.height,
        kept: false,
        created_at_ms,
        expires_at_ms: Some(created_at_ms.saturating_add(retention_ms)),
    }
}

fn upsert_video(
    catalog: &mut Catalog,
    asset: &CaptureAsset,
    metadata: CatalogVideoMetadata,
) -> AppResult<()> {
    let mut item = CatalogItem::video(asset, metadata);
    let item_id = item.id.clone();
    let existing = catalog.items.iter().find(|entry| entry.id == item_id);
    // O `kept` marcado durante a gravação sobrevive ao encerramento, como
    // sobrevive numa sequência reaberta.
    if let Some(previous) = existing
        && let Some(frame) = previous.frames.first()
        && frame.asset.kept
        && let Some(current) = item.frames.first_mut()
    {
        current.asset.kept = true;
        current.asset.expires_at_ms = None;
    }
    preserve_item_state(&mut item, existing);
    catalog.upsert(item);
    Ok(())
}

fn record_video<R: Runtime>(
    app: &AppHandle<R>,
    asset: &CaptureAsset,
    metadata: CatalogVideoMetadata,
) -> AppResult<()> {
    mutate_catalog(app, |catalog| upsert_video(catalog, asset, metadata))
}

/// Tira do catálogo o item de uma gravação que não deixou arquivo — cancelamento
/// ou falha antes do primeiro frame. Sem isto o histórico mostraria para sempre
/// um item "arquivo ausente" de um vídeo que nunca existiu.
fn forget_video<R: Runtime>(app: &AppHandle<R>, item_id: &str) {
    let _ = mutate_catalog(app, |catalog| {
        catalog.items.retain(|item| item.id != item_id);
        Ok(())
    });
}

fn apply_catalog_asset<R: Runtime>(
    app: &AppHandle<R>,
    catalog: &mut Catalog,
    asset: &CaptureAsset,
    edited: bool,
) -> AppResult<()> {
    if !catalog.update_asset(asset, edited) {
        let state = app.state::<RuntimeState>();
        if let Some(review) = state.current_sequence_review()?
            && review.frames.iter().any(|frame| frame.asset.id == asset.id)
        {
            upsert_sequence(catalog, &review)?;
            let _ = catalog.update_asset(asset, edited);
        } else {
            upsert_screenshot(catalog, asset)?;
            if edited {
                catalog.update_asset(asset, true);
            }
        }
    }
    Ok(())
}

fn staged_catalog_asset<R: Runtime>(
    app: &AppHandle<R>,
    asset: &CaptureAsset,
    edited: bool,
) -> AppResult<(PathBuf, Catalog, Catalog)> {
    let directory = catalog_directory(app)?;
    let previous = catalog::load(&directory)?;
    let mut updated = previous.clone();
    apply_catalog_asset(app, &mut updated, asset, edited)?;
    Ok((directory, previous, updated))
}

fn update_catalog_asset<R: Runtime>(
    app: &AppHandle<R>,
    asset: &CaptureAsset,
    edited: bool,
) -> AppResult<()> {
    mutate_catalog(app, |catalog| {
        apply_catalog_asset(app, catalog, asset, edited)
    })
}

#[tauri::command]
pub fn copy_asset_path(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    path: String,
) -> AppResult<CaptureAsset> {
    let mut updated = require_current_asset(&state, &path)?;
    let expected = PathBuf::from(&updated.path);
    let managed = assets::validate_exact_png(&expected, &path)?;
    updated.renew_retention()?;
    let (directory, previous, next) = staged_catalog_asset(&app, &updated, false)?;
    catalog::persist_then_external(&directory, &previous, &next, || {
        clipboard::copy_path(&app, &managed)
    })?;
    state.update_current_asset(updated.clone(), false)?;
    Ok(updated)
}

#[tauri::command]
pub fn copy_asset_image(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    path: String,
) -> AppResult<CaptureAsset> {
    let mut updated = require_current_asset(&state, &path)?;
    let expected = PathBuf::from(&updated.path);
    let managed = assets::validate_exact_png(&expected, &path)?;
    let png = fs::read(managed)?;
    updated.renew_retention()?;
    let (directory, previous, next) = staged_catalog_asset(&app, &updated, false)?;
    catalog::persist_then_external(&directory, &previous, &next, || {
        clipboard::copy_png(&app, &png)
    })?;
    state.update_current_asset(updated.clone(), false)?;
    Ok(updated)
}

#[tauri::command]
pub fn set_asset_kept(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    path: String,
    kept: bool,
) -> AppResult<CaptureAsset> {
    let mut updated = require_current_asset(&state, &path)?;
    let expected = PathBuf::from(&updated.path);
    let managed = assets::validate_exact_png(&expected, &path)?;
    updated.set_kept(kept)?;
    atomic_file::set_marker(&managed, "keep", kept)?;
    update_catalog_asset(&app, &updated, false)?;
    state.update_current_asset(updated.clone(), false)?;
    Ok(updated)
}

fn require_current_asset(state: &RuntimeState, path: &str) -> AppResult<CaptureAsset> {
    state
        .current_asset()?
        .filter(|asset| asset.path == path)
        .ok_or_else(|| AppError::file_unavailable("A captura atual não corresponde ao path."))
}

#[tauri::command]
pub fn open_asset_folder(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    path: String,
) -> AppResult<()> {
    let current = require_current_asset(&state, &path)?;
    let expected = PathBuf::from(&current.path);
    let managed = assets::validate_exact_png(&expected, &path)?;
    app.opener().reveal_item_in_dir(managed).map_err(|_| {
        AppError::new(
            "explorer_unavailable",
            "O Explorer não abriu a pasta.",
            true,
        )
    })
}

#[tauri::command]
pub fn list_history(app: AppHandle) -> AppResult<Vec<CatalogItem>> {
    let directory = catalog_directory(&app)?;
    fs::create_dir_all(&directory).map_err(|_| {
        AppError::new(
            "directory_unavailable",
            "O catálogo local não pode ser acessado com as permissões atuais.",
            true,
        )
    })?;
    fs::read_dir(&directory).map_err(|_| {
        AppError::new(
            "directory_unavailable",
            "O catálogo local não pode ser lido com as permissões atuais.",
            true,
        )
    })?;
    let mut current = catalog::load(&directory)?;
    let previous = current.clone();
    lifecycle::cleanup_expired(&mut current, now_ms()?);
    if current != previous {
        catalog::persist(&directory, &current)?;
    }
    Ok(current.items)
}

#[tauri::command]
pub fn open_history_item(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    item_id: String,
) -> AppResult<()> {
    let current = catalog::load(&catalog_directory(&app)?)?;
    let item = current.find(&item_id)?.clone();
    if item.trashed_at_ms.is_some() {
        return Err(AppError::file_unavailable(
            "Restaure o item da lixeira antes de reabri-lo.",
        ));
    }
    match item.kind {
        CatalogKind::Screenshot => {
            let asset = item.primary_asset().cloned().ok_or_else(|| {
                AppError::file_unavailable(
                    "O PNG está ausente. Verifique o path registrado no histórico.",
                )
            })?;
            let expected = PathBuf::from(&asset.path);
            assets::validate_exact_png(&expected, &asset.path)?;
            state.set_current_asset(asset.clone())?;
            shell::show_editor(&app)?;
            app.emit_to("editor", "capture-ready", &asset)?;
        }
        CatalogKind::Sequence => {
            let review = item.to_sequence_review()?;
            for frame in &review.frames {
                let expected = PathBuf::from(&frame.asset.path);
                assets::validate_exact_png(&expected, &frame.asset.path)?;
            }
            state.set_current_sequence_review(review.clone())?;
            shell::show_editor(&app)?;
            app.emit_to("editor", "sequence-ready", &review)?;
        }
        // RULE-video-recording-13: vídeo nunca é oferecido ao editor de imagem
        // nem à revisão de frames. O destino é o player do sistema.
        CatalogKind::Video => {
            let asset = item.to_video_asset()?;
            let expected = PathBuf::from(&asset.path);
            let managed = assets::validate_exact_video(&expected, &asset.path)?;
            app.opener()
                .open_path(assets::user_visible_path(&managed), None::<&str>)
                .map_err(|_| {
                    AppError::new(
                        "player_unavailable",
                        "O Windows não abriu o vídeo. Verifique se há um player associado a .mp4.",
                        true,
                    )
                })?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn copy_history_item_paths(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    item_id: String,
) -> AppResult<CatalogItem> {
    let directory = catalog_directory(&app)?;
    let previous = catalog::load(&directory)?;
    let mut next = previous.clone();
    let (paths, updated) = {
        let item = next.find_mut(&item_id)?;
        if item.trashed_at_ms.is_some() {
            return Err(AppError::file_unavailable(
                "Restaure o item antes de copiar seus caminhos.",
            ));
        }
        let kind = item.media_kind();
        let mut paths = Vec::new();
        let renewed_at = now_ms()?;
        for frame in &mut item.frames {
            if frame.removed {
                continue;
            }
            let expected = PathBuf::from(&frame.asset.path);
            paths.push(assets::validate_exact_media(
                &expected,
                &frame.asset.path,
                kind,
            )?);
            frame.asset.renew_retention_at(renewed_at)?;
        }
        if paths.is_empty() {
            return Err(AppError::file_unavailable(
                "O item não possui arquivo disponível para copiar.",
            ));
        }
        (paths, item.clone())
    };
    catalog::persist_then_external(&directory, &previous, &next, || {
        clipboard::copy_paths(&app, &paths)
    })?;
    if let Some(current) = state.current_asset()?
        && let Some(frame) = updated
            .frames
            .iter()
            .find(|frame| frame.asset.id == current.id)
    {
        state.update_current_asset(frame.asset.clone(), false)?;
    }
    Ok(updated)
}

#[tauri::command]
pub fn set_history_item_kept(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    item_id: String,
    kept: bool,
) -> AppResult<CatalogItem> {
    let updated = mutate_catalog(&app, |catalog| {
        let item = catalog.find_mut(&item_id)?;
        lifecycle::set_item_kept(item, kept, now_ms()?)?;
        Ok(item.clone())
    })?;
    if let Some(mut current) = state.current_asset()?
        && let Some(frame) = updated
            .frames
            .iter()
            .find(|frame| frame.asset.id == current.id)
    {
        current = frame.asset.clone();
        state.update_current_asset(current, false)?;
    }
    Ok(updated)
}

#[tauri::command]
pub fn set_history_item_trashed(
    app: AppHandle,
    item_id: String,
    trashed: bool,
) -> AppResult<CatalogItem> {
    mutate_catalog(&app, |catalog| {
        let item = catalog.find_mut(&item_id)?;
        item.trashed_at_ms = if trashed { Some(now_ms()?) } else { None };
        Ok(item.clone())
    })
}

#[tauri::command]
pub fn save_history_item_permanently(
    app: AppHandle,
    item_id: String,
    destination_directory: Option<String>,
) -> AppResult<CatalogItem> {
    let directory = destination_directory
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(storage_settings(&app)?.permanent_directory);
    let catalog_dir = catalog_directory(&app)?;
    let mut current = catalog::load(&catalog_dir)?;
    let source = current.find(&item_id)?.clone();
    let created = lifecycle::copy_permanently(&source, Path::new(&directory))?;
    let item = current.find_mut(&item_id)?;
    item.permanent_paths
        .extend(created.iter().map(|path| assets::user_visible_path(path)));
    let updated = item.clone();
    catalog::persist(&catalog_dir, &current)?;
    Ok(updated)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashPurgeResult {
    pub deleted_items: usize,
    pub deleted_files: usize,
    pub missing_files: usize,
    pub pending_files: usize,
    pub items: Vec<CatalogItem>,
}

#[tauri::command]
pub fn set_history_items_trashed(
    app: AppHandle,
    item_ids: Vec<String>,
    trashed: bool,
) -> AppResult<Vec<CatalogItem>> {
    mutate_catalog(&app, |catalog| {
        let now = now_ms()?;
        for item_id in &item_ids {
            // Um id que expirou entre o render e o clique não invalida o lote.
            let Ok(item) = catalog.find_mut(item_id) else {
                continue;
            };
            item.trashed_at_ms = if trashed { Some(now) } else { None };
        }
        Ok(catalog.items.clone())
    })
}

#[tauri::command]
pub fn empty_history_trash(app: AppHandle) -> AppResult<TrashPurgeResult> {
    mutate_catalog(&app, |catalog| {
        let report = lifecycle::purge_trashed(catalog);
        Ok(TrashPurgeResult {
            deleted_items: report.deleted_items,
            deleted_files: report.deleted_files,
            missing_files: report.missing_files,
            pending_files: report.pending_files,
            items: catalog.items.clone(),
        })
    })
}

#[tauri::command]
pub fn read_history_item_preview(
    app: AppHandle,
    item_id: String,
) -> AppResult<tauri::ipc::Response> {
    let current = catalog::load(&catalog_directory(&app)?)?;
    let item = current.find(&item_id)?;
    let asset = item.primary_asset().ok_or_else(|| {
        AppError::file_unavailable("O item não possui arquivo disponível para preview.")
    })?;
    let expected = PathBuf::from(&asset.path);
    // O vídeo não é uma imagem: a prévia vem do pôster gravado ao encerrar,
    // que é o último quadro real da gravação.
    let png = if item.kind == CatalogKind::Video {
        let managed = assets::validate_exact_video(&expected, &asset.path)?;
        let poster = video::poster_path(&managed).ok_or_else(|| {
            AppError::file_unavailable("O vídeo não tem miniatura registrada.")
        })?;
        fs::read(poster).map_err(|_| {
            AppError::file_unavailable("A miniatura deste vídeo não está mais no disco.")
        })?
    } else {
        let managed = assets::validate_exact_png(&expected, &asset.path)?;
        fs::read(managed)?
    };
    // O preview de hover não abre o editor: basta um PNG reduzido, grande o
    // suficiente para reconhecer a captura sem trafegar a imagem original.
    let preview =
        editor::make_preview_png(&png, HISTORY_PREVIEW_MAX_WIDTH, HISTORY_PREVIEW_MAX_HEIGHT)?;
    Ok(tauri::ipc::Response::new(preview))
}

/// O visualizador do historico troca de frame sem sair da tela, entao precisa de
/// uma imagem legivel — bem maior que o thumbnail de hover, ainda longe do teto
/// de 2048 que `make_preview_png` aceita.
const HISTORY_VIEWER_MAX_WIDTH: u32 = 1_600;
const HISTORY_VIEWER_MAX_HEIGHT: u32 = 1_200;

/// Caixa pedida ao redimensionador para um frame do visualizador.
///
/// `make_preview_png` escala para caber na caixa, inclusive para cima. Reduzir a
/// caixa ao tamanho gravado no catalogo evita que um recorte de 300 px vire um
/// PNG de 1600 px borrado e mais pesado que o original. O `max(1)` cobre um
/// catalogo antigo com dimensao zerada, que faria a caixa virar zero e o
/// redimensionador recusar o pedido.
pub fn viewer_preview_bounds(width: u32, height: u32) -> (u32, u32) {
    (
        HISTORY_VIEWER_MAX_WIDTH.min(width.max(1)),
        HISTORY_VIEWER_MAX_HEIGHT.min(height.max(1)),
    )
}

/// Imagem de um frame especifico do historico, para o visualizador. Difere de
/// `read_history_item_preview` em dois pontos: enderecca o frame pedido em vez do
/// primeiro utilizavel, e nao amplia capturas pequenas.
#[tauri::command]
pub fn read_history_frame_image(
    app: AppHandle,
    item_id: String,
    frame_id: String,
) -> AppResult<tauri::ipc::Response> {
    let current = catalog::load(&catalog_directory(&app)?)?;
    let item = current.find(&item_id)?;
    // O visualizador embutido desenha `<img>`; um `.mp4` ali só produziria uma
    // imagem quebrada. A recusa é explícita para que a biblioteca ofereça
    // "Reproduzir" em vez de "Visualizar" (RULE-video-recording-13).
    if item.kind == CatalogKind::Video {
        return Err(AppError::new(
            "video_not_viewable",
            "Vídeo não abre no visualizador de imagens; use Reproduzir.",
            true,
        ));
    }
    let frame = item
        .frames
        .iter()
        .find(|candidate| candidate.id == frame_id)
        .ok_or_else(|| {
            AppError::file_unavailable("O frame não pertence a este item do histórico.")
        })?;
    if frame.missing {
        return Err(AppError::file_unavailable(
            "O PNG deste frame não está mais no path registrado.",
        ));
    }
    let expected = PathBuf::from(&frame.asset.path);
    let managed = assets::validate_exact_png(&expected, &frame.asset.path)?;
    let png = fs::read(managed)?;
    let (max_width, max_height) = viewer_preview_bounds(frame.asset.width, frame.asset.height);
    let preview = editor::make_preview_png(&png, max_width, max_height)?;
    Ok(tauri::ipc::Response::new(preview))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sem header o editor antigo continua válido: valem as dims do asset.
    #[test]
    fn an_absent_edit_dimension_falls_back_to_the_asset() {
        assert_eq!(parse_dimension_header(None).unwrap(), None);
    }

    #[test]
    fn a_declared_edit_dimension_must_be_a_positive_integer() {
        assert_eq!(parse_dimension_header(Some("1280")).unwrap(), Some(1280));
        assert!(parse_dimension_header(Some("0")).is_err());
        assert!(parse_dimension_header(Some("-4")).is_err());
        assert!(parse_dimension_header(Some("abc")).is_err());
        assert!(parse_dimension_header(Some("12.5")).is_err());
    }

    #[test]
    fn never_asks_the_resizer_to_enlarge_a_small_capture() {
        assert_eq!(viewer_preview_bounds(320, 240), (320, 240));
    }

    #[test]
    fn caps_a_large_capture_at_the_viewer_limit() {
        assert_eq!(
            viewer_preview_bounds(3_840, 2_160),
            (HISTORY_VIEWER_MAX_WIDTH, HISTORY_VIEWER_MAX_HEIGHT)
        );
    }

    /// Uma dimensao zerada num catalogo antigo faria `make_preview_png` recusar o
    /// pedido e o frame apareceria como erro em vez de imagem.
    #[test]
    fn keeps_the_box_usable_when_the_catalog_records_a_zero() {
        assert_eq!(viewer_preview_bounds(0, 0), (1, 1));
    }

    fn copied_png() -> (tempfile::TempDir, PathBuf) {
        let directory = tempfile::tempdir().expect("tempdir");
        let png = directory.path().join("capture.png");
        fs::write(&png, b"png").expect("png");
        (directory, png)
    }

    /// AC-adjustable-selection-14 / RULE-adjustable-selection-05: o clipboard
    /// recusou, então o histórico nem é tocado e o PNG some.
    #[test]
    fn a_refused_clipboard_leaves_neither_file_nor_history_item() {
        let (_directory, png) = copied_png();
        let mut recorded = false;
        let result = commit_copied_capture(
            &png,
            || Err(AppError::new("clipboard_unavailable", "recusado", true)),
            || {
                recorded = true;
                Ok(())
            },
        );

        assert_eq!(result.unwrap_err().code, "clipboard_unavailable");
        assert!(!recorded);
        assert!(!png.exists());
    }

    /// AC-adjustable-selection-08: o item só entra no histórico depois de o
    /// clipboard aceitar, e o PNG permanece.
    #[test]
    fn the_history_item_is_recorded_only_after_the_clipboard_accepts() {
        let (_directory, png) = copied_png();
        let steps = std::cell::RefCell::new(Vec::new());
        commit_copied_capture(
            &png,
            || {
                steps.borrow_mut().push("clipboard");
                Ok(())
            },
            || {
                steps.borrow_mut().push("history");
                Ok(())
            },
        )
        .expect("copied");

        assert_eq!(*steps.borrow(), ["clipboard", "history"]);
        assert!(png.is_file());
    }

    /// Falha ao registrar depois da cópia também não deixa um PNG órfão.
    #[test]
    fn a_failed_history_write_removes_the_copied_png() {
        let (_directory, png) = copied_png();
        let result = commit_copied_capture(&png, || Ok(()), || Err(AppError::internal("catálogo")));

        assert!(result.is_err());
        assert!(!png.exists());
    }
}

#[tauri::command]
pub fn open_history_item_folder(app: AppHandle, item_id: String) -> AppResult<()> {
    let current = catalog::load(&catalog_directory(&app)?)?;
    let item = current.find(&item_id)?;
    let frame = item
        .frames
        .iter()
        .find(|frame| !frame.removed)
        .or_else(|| item.frames.first())
        .ok_or_else(|| AppError::file_unavailable("O item não possui path registrado."))?;
    let path = assets::validate_catalogued_capture_location(&frame.asset.path, item.media_kind())?;
    let result = if path.is_file() {
        app.opener().reveal_item_in_dir(path)
    } else {
        let parent = path
            .parent()
            .ok_or_else(|| AppError::file_unavailable("A pasta registrada não existe mais."))?;
        app.opener()
            .open_path(assets::user_visible_path(parent), None::<&str>)
    };
    result.map_err(|_| {
        AppError::new(
            "explorer_unavailable",
            "O Explorer não abriu a pasta.",
            true,
        )
    })
}

#[tauri::command]
pub fn get_storage_settings(app: AppHandle) -> AppResult<StorageSettings> {
    storage_settings(&app)
}

#[tauri::command]
pub fn save_storage_settings(
    app: AppHandle,
    storage: StorageSettings,
) -> AppResult<StorageSettings> {
    let directory = settings::settings_directory(&app_local_data(&app)?);
    settings::persist(&directory, &storage)?;
    Ok(storage)
}

pub fn initialize_persistence<R: Runtime>(app: &AppHandle<R>) -> AppResult<()> {
    let storage = storage_settings(app)?;
    fs::create_dir_all(&storage.capture_directory).map_err(|_| {
        AppError::file_unavailable(
            "O diretório configurado para novas capturas não está acessível.",
        )
    })?;
    let directory = catalog_directory(app)?;
    let mut current = catalog::load(&directory)?;
    let previous = current.clone();
    reconcile_interrupted_videos(&mut current);
    lifecycle::cleanup_expired(&mut current, now_ms()?);
    if current != previous {
        catalog::persist(&directory, &current)?;
    }
    Ok(())
}

/// Fecha as gravações que o processo anterior deixou em aberto.
///
/// Nenhum item pode continuar `Recording` depois de reabrir o app: não existe
/// worker escrevendo nele. Com arquivo no disco o item vira `Partial` e diz por
/// quê — é o parcial de uma queda, que RULE-video-recording-12 manda preservar.
/// Sem arquivo, some do catálogo: a gravação não chegou a produzir nada.
pub fn reconcile_interrupted_videos(catalog: &mut Catalog) {
    catalog.items.retain_mut(|item| {
        if !item.is_recording() {
            return true;
        }
        let has_file = item
            .frames
            .first()
            .is_some_and(|frame| Path::new(&frame.asset.path).is_file());
        if !has_file {
            return false;
        }
        let size_bytes = item
            .frames
            .first()
            .and_then(|frame| fs::metadata(&frame.asset.path).ok())
            .map_or(0, |meta| meta.len());
        if let Some(video) = item.video.as_mut() {
            video.status = VideoStatus::Partial;
            video.size_bytes = size_bytes;
            video.failure = Some(video::VideoFailure {
                code: "recording_interrupted".to_string(),
                message:
                    "O app foi encerrado durante a gravação; o vídeo até o ponto gravado foi preservado."
                        .to_string(),
                recoverable: true,
            });
            item.title = catalog::video_title(video);
        }
        true
    });
}

#[tauri::command]
pub fn get_hotkey_settings(state: State<'_, RuntimeState>) -> AppResult<HotkeySettings> {
    state.hotkey_settings()
}

pub(crate) fn parse_hotkey_settings(settings: &HotkeySettings) -> AppResult<[Shortcut; 4]> {
    settings.validate_text()?;
    let parse = |raw: &str, label: &str| {
        raw.trim().parse::<Shortcut>().map_err(|_| {
            AppError::new(
                "invalid_hotkey",
                format!("O atalho de {label} não é reconhecido pelo Windows."),
                true,
            )
        })
    };
    let shortcuts = [
        parse(&settings.launcher, assets::CHOOSE_FLOW_LABEL)?,
        parse(&settings.screenshot, "screenshot")?,
        parse(&settings.recording, "gravação")?,
        parse(&settings.video, "vídeo")?,
    ];
    // Duas combinações distintas no texto podem virar o mesmo acelerador depois
    // do parse; a comparação por pares pega isso sem crescer a cada modo novo.
    for (index, current) in shortcuts.iter().enumerate() {
        if shortcuts[index + 1..].contains(current) {
            return Err(AppError::new(
                "hotkey_conflict",
                assets::HOTKEY_CONFLICT_MESSAGE,
                true,
            ));
        }
    }
    Ok(shortcuts)
}

pub(crate) fn register_persisted_shortcuts(app: &App) {
    let state = app.state::<RuntimeState>();
    let loaded = app
        .path()
        .app_local_data_dir()
        .map_err(|_| AppError::file_unavailable("O diretório local não está disponível."))
        .and_then(|root| assets::load_hotkey_settings(&assets::hotkey_settings_directory(&root)));
    let mut warnings = Vec::new();
    let settings = match loaded {
        Ok(settings) => settings,
        Err(error) => {
            warnings.push(error.message);
            HotkeySettings::default()
        }
    };
    let registration = parse_hotkey_settings(&settings).and_then(|shortcuts| {
        app.global_shortcut()
            .register_multiple(shortcuts)
            .map_err(|_| {
                AppError::new(
                    "hotkey_conflict",
                    "Um ou mais atalhos estão ocupados por outro aplicativo.",
                    true,
                )
            })
    });
    let _ = state.set_hotkey_settings(settings);
    if let Err(error) = registration {
        let _ = app.global_shortcut().unregister_all();
        warnings.push(error.message);
    }
    let _ = state.set_shortcut_warnings(warnings);
}

fn apply_hotkey_settings<R: Runtime>(
    app: &AppHandle<R>,
    settings: HotkeySettings,
) -> AppResult<HotkeySettings> {
    let normalized = HotkeySettings {
        launcher: settings.launcher.trim().to_string(),
        screenshot: settings.screenshot.trim().to_string(),
        recording: settings.recording.trim().to_string(),
        video: settings.video.trim().to_string(),
    };
    let new_shortcuts = parse_hotkey_settings(&normalized)?;
    let state = app.state::<RuntimeState>();
    let previous = state.hotkey_settings()?;
    let previous_shortcuts = parse_hotkey_settings(&previous)?;
    let directory = app
        .path()
        .app_local_data_dir()
        .map(|root| assets::hotkey_settings_directory(&root))
        .map_err(|_| {
            AppError::file_unavailable("O diretório local de configurações não está disponível.")
        })?;

    app.global_shortcut().unregister_all().map_err(|_| {
        AppError::new(
            "hotkey_registration_failed",
            "Os atalhos atuais não puderam ser liberados.",
            true,
        )
    })?;
    if app
        .global_shortcut()
        .register_multiple(new_shortcuts)
        .is_err()
    {
        let _ = app.global_shortcut().unregister_all();
        let rollback = app
            .global_shortcut()
            .register_multiple(previous_shortcuts)
            .is_ok();
        let warning = if rollback {
            "A combinação está em conflito; os atalhos anteriores continuam ativos."
        } else {
            "A combinação está em conflito e o rollback falhou; use o tray para corrigir."
        };
        state.set_shortcut_warnings(vec![warning.to_string()])?;
        return Err(AppError::new("hotkey_conflict", warning, true));
    }

    if let Err(error) = assets::persist_hotkey_settings(&directory, &normalized) {
        let _ = app.global_shortcut().unregister_all();
        let rollback = app
            .global_shortcut()
            .register_multiple(previous_shortcuts)
            .is_ok();
        state.set_shortcut_warnings(vec![if rollback {
            "A gravação falhou; os atalhos anteriores continuam ativos.".to_string()
        } else {
            "A gravação e o rollback falharam; use o tray para corrigir.".to_string()
        }])?;
        return Err(error);
    }

    state.set_hotkey_settings(normalized.clone())?;
    state.set_shortcut_warnings(Vec::new())?;
    Ok(normalized)
}

#[tauri::command]
pub async fn save_hotkey_settings(
    app: AppHandle,
    settings: HotkeySettings,
) -> AppResult<HotkeySettings> {
    let worker_app = app.clone();
    let saved =
        tauri::async_runtime::spawn_blocking(move || apply_hotkey_settings(&worker_app, settings))
            .await
            .map_err(|_| AppError::internal("O worker de atalhos foi interrompido."))??;
    app.emit("hotkeys-updated", &saved)?;
    Ok(saved)
}

/// Credenciais informadas na tela de entrada. Ficam confinadas ao processo
/// nativo: nada e persistido antes de o aioson.com confirmar a conta.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignInRequest {
    email: String,
    password: String,
}

#[tauri::command]
pub fn account_state(state: State<'_, AccountRuntime>) -> AppResult<AccountState> {
    state.snapshot()
}

#[tauri::command]
pub async fn account_sign_in(
    app: AppHandle,
    credentials: SignInRequest,
) -> AppResult<AccountState> {
    account::sign_in(&app, &credentials.email, &credentials.password).await
}

#[tauri::command]
pub fn account_sign_out(app: AppHandle) -> AppResult<AccountState> {
    account::sign_out(&app)
}

/// Abre uma pagina do aioson.com no navegador padrao, pelo mesmo plugin que
/// `open_asset_folder` ja usa. O destino passa pela allowlist do processo
/// nativo: o webview pede, mas nao escolhe o endereco.
#[tauri::command]
pub fn open_aioson_url(app: AppHandle, url: String) -> AppResult<()> {
    if !account::api::allowed_external_url(&url) {
        return Err(AppError::new(
            "invalid_url",
            "Este endereço não pertence ao aioson.com.",
            false,
        ));
    }
    app.opener()
        .open_url(url.trim(), None::<&str>)
        .map_err(|_| {
            AppError::new(
                "browser_unavailable",
                "O navegador padrão não abriu a página do aioson.com.",
                true,
            )
        })
}

#[tauri::command]
pub fn get_autostart_state(app: AppHandle) -> AutostartState {
    autostart::state(&app)
}

/// Devolve sempre o estado relido do registro: quando o Windows recusa, o toggle
/// volta desligado com o motivo em `lastError` em vez de mentir.
#[tauri::command]
pub fn set_autostart_enabled(app: AppHandle, enabled: bool) -> AutostartState {
    autostart::set_enabled(&app, enabled)
}

#[tauri::command]
pub fn runtime_snapshot(state: State<'_, RuntimeState>) -> AppResult<RuntimeSnapshot> {
    Ok(RuntimeSnapshot {
        phase: state.coordinator.phase()?,
        active_target: state.active_target()?,
        has_current_asset: state.current_asset()?.is_some(),
        has_current_sequence_review: state.current_sequence_review()?.is_some(),
        has_current_video_result: state.current_video_result()?.is_some(),
        active_mode: state.active_selection()?.map(|selection| selection.mode),
        capture_in_flight: state.capture_in_flight()?,
        shortcut_warnings: state.shortcut_warnings()?,
    })
}
