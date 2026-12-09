use std::sync::{
    Arc, Mutex, MutexGuard,
    atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering},
};

use serde::{Deserialize, Serialize};
use tauri::{
    App, AppHandle, Emitter, Listener, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Runtime,
    WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::{
    AppError, AppResult, autostart,
    account::{self, AccountRuntime, SessionState},
    assets::HotkeySettings,
    capture::{
        self, CaptureAsset,
        geometry::{PhysicalRect, RgbaFrame},
        protection::CaptureNotes,
        sequence::{SequenceReview, SequenceSession},
    },
    commands,
    region_frame::{self, FrameTone},
    video::{AudioControl, VideoResult, VideoSession},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CoordinatorPhase {
    Idle,
    Selecting,
    /// Região escolhida para gravar, esperando o operador iniciar. A gravação
    /// não começa sozinha ao soltar o mouse: o operador prepara a tela e só
    /// então inicia pelo atalho do modo, pelo Enter ou pelo botão do painel.
    Armed,
    Recording,
    Review,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CaptureMode {
    Screenshot,
    Recording,
    Video,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureSelectionContext {
    pub mode: CaptureMode,
    pub target: CaptureTarget,
    /// Displays existentes ao abrir a seleção; o overlay só anuncia a troca por
    /// Tab quando existe outro display para onde ir.
    #[serde(default = "single_display")]
    pub display_count: usize,
    /// Imagem congelada do display, capturada antes de o overlay aparecer. O
    /// overlay a pinta como fundo opaco: a seleção deixa de depender da
    /// transparência da janela, que em alguns monitores vira tela preta.
    #[serde(default)]
    pub backdrop: Option<BackdropInfo>,
    /// Áreas da imagem congelada que vieram do caminho alternativo e janelas
    /// protegidas que nenhum caminho entregou, em pixels físicos locais ao
    /// display. O overlay as cruza com a região marcada para a nota ou o aviso
    /// da barra (AC-adjustable-selection-16/17).
    #[serde(default)]
    pub capture_notes: CaptureNotes,
    /// Seleção aberta pelo atalho "Selecionar e escolher": a região marcada
    /// oferece Copiar, Salvar, 30 s e Vídeo na mesma barra
    /// (CAP-select-then-choose-entry). O modo continua `Screenshot` até o
    /// operador escolher 30 s ou Vídeo. `serde(default)` mantém os contextos
    /// sem o campo valendo como seleção comum.
    #[serde(default)]
    pub choose_mode: bool,
}

impl CaptureSelectionContext {
    /// O mesmo contexto em outro display: só alvo, imagem congelada e notas
    /// mudam. O modo e a escolha da barra continuam os da seleção aberta
    /// (AC-select-then-choose-01).
    pub fn moved_to(
        mut self,
        target: CaptureTarget,
        backdrop: Option<BackdropInfo>,
        capture_notes: CaptureNotes,
    ) -> Self {
        self.target = target;
        self.backdrop = backdrop;
        self.capture_notes = capture_notes;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackdropInfo {
    pub id: u64,
    pub width: u32,
    pub height: u32,
}

/// Imagem congelada da seleção ativa. Também é a fonte do screenshot: o PNG sai
/// exatamente do que o operador viu ao arrastar.
#[derive(Debug, Clone)]
pub struct SelectionBackdrop {
    pub id: u64,
    pub target_id: String,
    pub frame: Arc<RgbaFrame>,
}

impl SelectionBackdrop {
    /// Onde `region` (coordenadas de desktop) cai dentro desta imagem.
    ///
    /// `None` quando a imagem não é do display da seleção ou não o cobre
    /// inteiro: aí o screenshot volta a ser capturado da tela ao vivo.
    pub fn local_region(&self, target: &CaptureTarget, region: PhysicalRect) -> Option<PhysicalRect> {
        if self.target_id != target.id
            || self.frame.width != target.width
            || self.frame.height != target.height
        {
            return None;
        }
        Some(PhysicalRect {
            x: region.x.checked_sub(target.origin_x)?,
            y: region.y.checked_sub(target.origin_y)?,
            width: region.width,
            height: region.height,
        })
    }
}

/// Gravação armada: região e display definidos, worker ainda não iniciado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArmedRecording {
    pub mode: CaptureMode,
    pub target: CaptureTarget,
    pub region: PhysicalRect,
}

fn single_display() -> usize {
    1
}

pub const RECORDING_RUNNING: u8 = 0;
pub const RECORDING_STOP: u8 = 1;
pub const RECORDING_CANCEL: u8 = 2;
pub const VIDEO_PAUSE_REQUESTED: u8 = 3;
pub const VIDEO_PAUSED: u8 = 4;
pub const VIDEO_RESUME_REQUESTED: u8 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartDecision {
    Started,
    FocusExisting(CoordinatorPhase),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureTarget {
    pub id: String,
    pub name: String,
    pub origin_x: i32,
    pub origin_y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
}

impl CaptureTarget {
    pub fn bounds(&self) -> PhysicalRect {
        PhysicalRect {
            x: self.origin_x,
            y: self.origin_y,
            width: self.width,
            height: self.height,
        }
    }
}

#[derive(Debug)]
pub struct CaptureCoordinator {
    phase: Mutex<CoordinatorPhase>,
}

impl Default for CaptureCoordinator {
    fn default() -> Self {
        Self {
            phase: Mutex::new(CoordinatorPhase::Idle),
        }
    }
}

impl CaptureCoordinator {
    pub fn phase(&self) -> AppResult<CoordinatorPhase> {
        Ok(*lock(&self.phase)?)
    }

    pub fn request_selection(&self) -> AppResult<StartDecision> {
        let mut phase = lock(&self.phase)?;
        match *phase {
            CoordinatorPhase::Selecting | CoordinatorPhase::Armed | CoordinatorPhase::Recording => {
                Ok(StartDecision::FocusExisting(*phase))
            }
            CoordinatorPhase::Idle | CoordinatorPhase::Review => {
                *phase = CoordinatorPhase::Selecting;
                Ok(StartDecision::Started)
            }
        }
    }

    pub fn complete_review(&self) -> AppResult<()> {
        let mut phase = lock(&self.phase)?;
        if *phase != CoordinatorPhase::Selecting {
            return Err(AppError::new(
                "capture_state_changed",
                "A seleção deixou de ser a operação ativa.",
                true,
            ));
        }
        *phase = CoordinatorPhase::Review;
        Ok(())
    }

    /// Copiar fecha a seleção sem abrir o editor: não há revisão pendente.
    pub fn complete_copy(&self) -> AppResult<()> {
        let mut phase = lock(&self.phase)?;
        if *phase != CoordinatorPhase::Selecting {
            return Err(AppError::new(
                "capture_state_changed",
                "A seleção deixou de ser a operação ativa.",
                true,
            ));
        }
        *phase = CoordinatorPhase::Idle;
        Ok(())
    }

    /// Seleção concluída para um modo com duração: a região fica marcada na tela
    /// e o worker só nasce quando o operador iniciar.
    pub fn arm_recording(&self) -> AppResult<()> {
        let mut phase = lock(&self.phase)?;
        if *phase != CoordinatorPhase::Selecting {
            return Err(AppError::new(
                "capture_state_changed",
                "A seleção deixou de ser a operação ativa.",
                true,
            ));
        }
        *phase = CoordinatorPhase::Armed;
        Ok(())
    }

    pub fn start_recording(&self) -> AppResult<()> {
        let mut phase = lock(&self.phase)?;
        if !matches!(*phase, CoordinatorPhase::Selecting | CoordinatorPhase::Armed) {
            return Err(AppError::new(
                "capture_state_changed",
                "A seleção deixou de ser a operação ativa.",
                true,
            ));
        }
        *phase = CoordinatorPhase::Recording;
        Ok(())
    }

    /// Armar pela barra "Selecionar e escolher" falhou antes de o painel
    /// aparecer: a região volta a ficar marcada sobre a imagem congelada, com o
    /// motivo na barra (AC-select-then-choose-08). Fora de `Armed`, nada muda.
    pub fn return_to_selecting(&self) -> AppResult<()> {
        let mut phase = lock(&self.phase)?;
        if *phase == CoordinatorPhase::Armed {
            *phase = CoordinatorPhase::Selecting;
        }
        Ok(())
    }

    /// O início falhou antes de existir gravação: a região continua armada para
    /// o operador tentar de novo ou cancelar.
    pub fn return_to_armed(&self) -> AppResult<()> {
        let mut phase = lock(&self.phase)?;
        if *phase == CoordinatorPhase::Recording {
            *phase = CoordinatorPhase::Armed;
        }
        Ok(())
    }

    pub fn finish_recording(&self) -> AppResult<()> {
        let mut phase = lock(&self.phase)?;
        if *phase != CoordinatorPhase::Recording {
            return Err(AppError::new(
                "capture_state_changed",
                "A gravação deixou de ser a operação ativa.",
                true,
            ));
        }
        *phase = CoordinatorPhase::Review;
        Ok(())
    }

    pub fn cancel_recording(&self) -> AppResult<()> {
        let mut phase = lock(&self.phase)?;
        if *phase == CoordinatorPhase::Recording {
            *phase = CoordinatorPhase::Idle;
        }
        Ok(())
    }

    pub fn cancel_selection(&self) -> AppResult<()> {
        let mut phase = lock(&self.phase)?;
        if matches!(*phase, CoordinatorPhase::Selecting | CoordinatorPhase::Armed) {
            *phase = CoordinatorPhase::Idle;
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct RuntimeState {
    pub coordinator: CaptureCoordinator,
    active_selection: Mutex<Option<CaptureSelectionContext>>,
    active_sequence: Mutex<Option<SequenceSession>>,
    sequence_control: Mutex<Option<Arc<AtomicU8>>>,
    active_video: Mutex<Option<VideoSession>>,
    video_control: Mutex<Option<Arc<AtomicU8>>>,
    /// Fontes de áudio da gravação em curso. Vive fora de `video_control`
    /// porque o mudo é um comando do operador, não um sinal de encerramento.
    video_audio: Mutex<Option<Arc<AudioControl>>>,
    current_asset: Mutex<Option<CaptureAsset>>,
    current_sequence_review: Mutex<Option<SequenceReview>>,
    current_video_result: Mutex<Option<VideoResult>>,
    restore_editor_on_cancel: Mutex<bool>,
    capture_in_flight: Mutex<bool>,
    hotkey_settings: Mutex<HotkeySettings>,
    shortcut_warnings: Mutex<Vec<String>>,
    /// Geração da seleção ativa: o thread que segue o cursor entre displays
    /// termina quando outra seleção assume, evitando dois seguidores vivos.
    selection_epoch: AtomicU64,
    /// Região marcada no modo print: o seguidor de cursor não troca mais o
    /// display da seleção (RULE-adjustable-selection-03). Só o Tab troca.
    selection_pinned: AtomicBool,
    backdrop: Mutex<Option<SelectionBackdrop>>,
    backdrop_counter: AtomicU64,
    armed: Mutex<Option<ArmedRecording>>,
}

impl RuntimeState {
    pub fn backdrop(&self) -> AppResult<Option<SelectionBackdrop>> {
        Ok(lock(&self.backdrop)?.clone())
    }

    pub fn set_backdrop(&self, backdrop: Option<SelectionBackdrop>) -> AppResult<()> {
        *lock(&self.backdrop)? = backdrop;
        Ok(())
    }

    pub fn next_backdrop_id(&self) -> u64 {
        self.backdrop_counter.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn armed(&self) -> AppResult<Option<ArmedRecording>> {
        Ok(lock(&self.armed)?.clone())
    }

    pub fn set_armed(&self, armed: Option<ArmedRecording>) -> AppResult<()> {
        *lock(&self.armed)? = armed;
        Ok(())
    }

    /// Retira a gravação armada de uma vez: atalho e botão apertados quase
    /// juntos não disparam dois workers.
    pub fn take_armed(&self) -> AppResult<Option<ArmedRecording>> {
        Ok(lock(&self.armed)?.take())
    }

    pub fn active_selection(&self) -> AppResult<Option<CaptureSelectionContext>> {
        Ok(lock(&self.active_selection)?.clone())
    }

    pub fn set_active_selection(
        &self,
        selection: Option<CaptureSelectionContext>,
    ) -> AppResult<()> {
        *lock(&self.active_selection)? = selection;
        Ok(())
    }

    pub fn active_target(&self) -> AppResult<Option<CaptureTarget>> {
        Ok(self.active_selection()?.map(|selection| selection.target))
    }

    /// Nova seleção: outra geração para o seguidor, e a região começa solta.
    pub fn bump_selection_epoch(&self) -> u64 {
        self.selection_pinned.store(false, Ordering::SeqCst);
        self.selection_epoch.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn selection_epoch(&self) -> u64 {
        self.selection_epoch.load(Ordering::SeqCst)
    }

    pub fn set_selection_pinned(&self, pinned: bool) {
        self.selection_pinned.store(pinned, Ordering::SeqCst);
    }

    pub fn selection_pinned(&self) -> bool {
        self.selection_pinned.load(Ordering::SeqCst)
    }

    pub fn current_asset(&self) -> AppResult<Option<CaptureAsset>> {
        Ok(lock(&self.current_asset)?.clone())
    }

    pub fn set_current_asset(&self, asset: CaptureAsset) -> AppResult<()> {
        *lock(&self.current_asset)? = Some(asset);
        *lock(&self.current_sequence_review)? = None;
        *lock(&self.current_video_result)? = None;
        Ok(())
    }

    pub fn set_current_asset_preserving_review(&self, asset: CaptureAsset) -> AppResult<()> {
        self.update_current_asset(asset, false)
    }

    pub fn update_current_asset(&self, asset: CaptureAsset, edited: bool) -> AppResult<()> {
        *lock(&self.current_asset)? = Some(asset.clone());
        if let Some(review) = lock(&self.current_sequence_review)?.as_mut()
            && let Some(frame) = review
                .frames
                .iter_mut()
                .find(|frame| frame.asset.id == asset.id)
        {
            frame.asset = asset;
            frame.edited |= edited;
        }
        Ok(())
    }

    pub fn current_sequence_review(&self) -> AppResult<Option<SequenceReview>> {
        Ok(lock(&self.current_sequence_review)?.clone())
    }

    pub fn set_current_sequence_review(&self, review: SequenceReview) -> AppResult<()> {
        *lock(&self.current_sequence_review)? = Some(review);
        *lock(&self.current_asset)? = None;
        *lock(&self.current_video_result)? = None;
        Ok(())
    }

    pub fn current_video_result(&self) -> AppResult<Option<VideoResult>> {
        Ok(lock(&self.current_video_result)?.clone())
    }

    pub fn set_current_video_result(&self, result: VideoResult) -> AppResult<()> {
        *lock(&self.current_video_result)? = Some(result);
        *lock(&self.current_asset)? = None;
        *lock(&self.current_sequence_review)? = None;
        Ok(())
    }

    pub fn active_sequence(&self) -> AppResult<Option<SequenceSession>> {
        Ok(lock(&self.active_sequence)?.clone())
    }

    pub fn active_video(&self) -> AppResult<Option<VideoSession>> {
        let mut session = lock(&self.active_video)?.clone();
        if let Some(active) = session.as_mut() {
            if let Some(phase) = self.video_phase()? {
                active.phase = phase;
            }
        }
        Ok(session)
    }

    pub fn begin_sequence(
        &self,
        session: SequenceSession,
        control: Arc<AtomicU8>,
    ) -> AppResult<()> {
        let mut active = lock(&self.active_sequence)?;
        let mut active_control = lock(&self.sequence_control)?;
        if active.is_some() || active_control.is_some() || lock(&self.active_video)?.is_some() {
            return Err(AppError::new(
                "capture_busy",
                "Já existe uma gravação ativa.",
                true,
            ));
        }
        *active = Some(session);
        *active_control = Some(control);
        Ok(())
    }

    pub fn begin_video(
        &self,
        session: VideoSession,
        control: Arc<AtomicU8>,
        audio: Arc<AudioControl>,
    ) -> AppResult<()> {
        let mut active = lock(&self.active_video)?;
        let mut active_control = lock(&self.video_control)?;
        if active.is_some() || active_control.is_some() || lock(&self.active_sequence)?.is_some() {
            return Err(AppError::new(
                "capture_busy",
                "Já existe uma gravação ativa.",
                true,
            ));
        }
        *active = Some(session);
        *active_control = Some(control);
        *lock(&self.video_audio)? = Some(audio);
        Ok(())
    }

    /// Fontes de áudio da gravação em curso, para o HUD ler e silenciar.
    pub fn video_audio(&self) -> AppResult<Option<Arc<AudioControl>>> {
        Ok(lock(&self.video_audio)?.clone())
    }

    pub fn signal_sequence(&self, signal: u8) -> AppResult<()> {
        signal_control(&self.sequence_control, signal)
    }

    pub fn signal_video(&self, signal: u8) -> AppResult<()> {
        let control = lock(&self.video_control)?.clone().ok_or_else(|| {
            AppError::new("recording_not_active", "Não existe uma gravação ativa.", true)
        })?;
        signal_video_control(&control, signal)
    }

    pub fn video_phase(&self) -> AppResult<Option<crate::video::VideoPhase>> {
        Ok(lock(&self.video_control)?.as_ref().map(|control| {
            crate::video::VideoPhase::from_control(control.load(Ordering::SeqCst))
        }))
    }

    /// Encerra a gravação ativa, seja ela qual for. O fechamento da janela e o
    /// atalho valem para os dois modos sem precisar perguntar qual está em curso.
    pub fn signal_active_recording(&self, signal: u8) {
        let _ = self.signal_sequence(signal);
        let _ = self.signal_video(signal);
    }

    pub fn clear_sequence(&self) -> AppResult<()> {
        *lock(&self.active_sequence)? = None;
        *lock(&self.sequence_control)? = None;
        Ok(())
    }

    pub fn clear_video(&self) -> AppResult<()> {
        *lock(&self.active_video)? = None;
        *lock(&self.video_control)? = None;
        *lock(&self.video_audio)? = None;
        Ok(())
    }

    pub fn set_restore_editor(&self, restore: bool) -> AppResult<()> {
        *lock(&self.restore_editor_on_cancel)? = restore;
        Ok(())
    }

    pub fn take_restore_editor(&self) -> AppResult<bool> {
        let mut restore = lock(&self.restore_editor_on_cancel)?;
        let value = *restore;
        *restore = false;
        Ok(value)
    }

    pub fn add_shortcut_warning(&self, warning: String) -> AppResult<()> {
        lock(&self.shortcut_warnings)?.push(warning);
        Ok(())
    }

    pub fn shortcut_warnings(&self) -> AppResult<Vec<String>> {
        Ok(lock(&self.shortcut_warnings)?.clone())
    }

    pub fn set_shortcut_warnings(&self, warnings: Vec<String>) -> AppResult<()> {
        *lock(&self.shortcut_warnings)? = warnings;
        Ok(())
    }

    pub fn hotkey_settings(&self) -> AppResult<HotkeySettings> {
        Ok(lock(&self.hotkey_settings)?.clone())
    }

    pub fn set_hotkey_settings(&self, settings: HotkeySettings) -> AppResult<()> {
        *lock(&self.hotkey_settings)? = settings;
        Ok(())
    }

    pub fn begin_capture_commit(&self) -> AppResult<()> {
        let mut in_flight = lock(&self.capture_in_flight)?;
        if *in_flight {
            return Err(AppError::new(
                "capture_busy",
                "A captura atual ainda está sendo materializada.",
                true,
            ));
        }
        *in_flight = true;
        Ok(())
    }

    pub fn finish_capture_commit(&self) -> AppResult<()> {
        *lock(&self.capture_in_flight)? = false;
        Ok(())
    }

    pub fn capture_in_flight(&self) -> AppResult<bool> {
        Ok(*lock(&self.capture_in_flight)?)
    }
}

fn lock<T>(mutex: &Mutex<T>) -> AppResult<MutexGuard<'_, T>> {
    mutex
        .lock()
        .map_err(|_| AppError::internal("O estado residente precisa ser reiniciado."))
}

fn signal_control(slot: &Mutex<Option<Arc<AtomicU8>>>, signal: u8) -> AppResult<()> {
    let control = lock(slot)?.clone().ok_or_else(|| {
        AppError::new(
            "recording_not_active",
            "Não existe uma gravação ativa.",
            true,
        )
    })?;
    let _ = control.compare_exchange(
        RECORDING_RUNNING,
        signal,
        Ordering::SeqCst,
        Ordering::SeqCst,
    );
    Ok(())
}

pub fn signal_video_control(control: &AtomicU8, signal: u8) -> AppResult<()> {
    loop {
        let current = control.load(Ordering::SeqCst);
        let allowed = match signal {
            VIDEO_PAUSE_REQUESTED => current == RECORDING_RUNNING,
            VIDEO_RESUME_REQUESTED => current == VIDEO_PAUSED,
            RECORDING_STOP | RECORDING_CANCEL => !matches!(current, RECORDING_STOP | RECORDING_CANCEL),
            _ => false,
        };
        if !allowed {
            return Err(AppError::new("recording_transition_unavailable", "A gravação já mudou de estado. Aguarde a atualização do painel.", true));
        }
        if control.compare_exchange(current, signal, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            return Ok(());
        }
    }
}

/// Marca o HUD de gravação como invisível para as APIs de captura, mantendo-o visível
/// para o usuário. É o que permite parar de esconder/mostrar a janela a cada sondagem.
/// Retorna `false` quando o sistema não aceita a exclusão (Windows anterior ao 10 2004),
/// e aí o worker volta a esconder o chrome só na hora de gravar o frame.
#[cfg(target_os = "windows")]
pub fn exclude_chrome_from_capture<R: Runtime>(app: &AppHandle<R>, labels: &[&str]) -> bool {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE,
    };

    let mut applied_any = false;
    for label in labels {
        let Some(window) = app.get_webview_window(label) else {
            continue;
        };
        let Ok(handle) = window.hwnd() else {
            return false;
        };
        // SAFETY: o handle vem de uma janela viva que acabou de ser resolvida.
        let applied =
            unsafe { SetWindowDisplayAffinity(HWND(handle.0 as _), WDA_EXCLUDEFROMCAPTURE) };
        if applied.is_err() {
            return false;
        }
        applied_any = true;
    }
    applied_any
}

#[cfg(not(target_os = "windows"))]
pub fn exclude_chrome_from_capture<R: Runtime>(_app: &AppHandle<R>, _labels: &[&str]) -> bool {
    false
}

pub fn run() {
    let shortcut_plugin = tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, shortcut, event| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            let state = app.state::<RuntimeState>();
            let Ok(settings) = state.hotkey_settings() else {
                return;
            };
            let Ok([launcher, screenshot, recording, video]) =
                commands::parse_hotkey_settings(&settings)
            else {
                return;
            };
            if shortcut == &launcher {
                // "Selecionar e escolher": a seleção abre direto, e o modo é
                // escolhido na barra da região marcada (AC-select-then-choose-01).
                let _ = begin_choice_selection(app);
            } else if shortcut == &screenshot {
                let _ = begin_selection(app, CaptureMode::Screenshot);
            } else if shortcut == &recording || shortcut == &video {
                let mode = if shortcut == &video {
                    CaptureMode::Video
                } else {
                    CaptureMode::Recording
                };
                let recording_active = match mode {
                    CaptureMode::Video => state.active_video().ok().flatten().is_some(),
                    _ => state.active_sequence().ok().flatten().is_some(),
                };
                match duration_hotkey_action(
                    mode,
                    recording_active,
                    armed_mode(&state),
                    choice_open(&state),
                ) {
                    DurationHotkeyAction::Stop if mode == CaptureMode::Video => {
                        let _ = state.signal_video(RECORDING_STOP);
                    }
                    DurationHotkeyAction::Stop => {
                        let _ = state.signal_sequence(RECORDING_STOP);
                    }
                    DurationHotkeyAction::StartArmed => commands::spawn_start_armed(app.clone()),
                    DurationHotkeyAction::ChooseOnRegion => {
                        let _ = choose_on_region(app, mode);
                    }
                    DurationHotkeyAction::BeginSelection => {
                        let _ = begin_selection(app, mode);
                    }
                }
            }
        })
        .build();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            let _ = relaunch_target(app);
        }))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        // O nome da entrada e o argumento sao fixos: o hook de desinstalacao do
        // NSIS apaga esse nome e o `setup` reconhece esse argumento.
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .app_name(autostart::AUTOSTART_ENTRY_NAME)
                .arg(autostart::AUTOSTART_ARGUMENT)
                .build(),
        )
        .plugin(shortcut_plugin)
        .manage(RuntimeState::default())
        .manage(AccountRuntime::default())
        .invoke_handler(tauri::generate_handler![
            commands::native_environment,
            commands::show_launcher,
            commands::hide_launcher,
            commands::hide_current_window,
            commands::window_minimize,
            commands::window_toggle_maximize,
            commands::window_is_maximized,
            commands::window_close,
            commands::window_start_drag,
            commands::begin_region_capture,
            commands::begin_recording,
            commands::begin_video_recording,
            commands::active_capture_context,
            commands::complete_region_capture,
            commands::copy_region_capture,
            commands::cancel_region_capture,
            commands::cycle_capture_display,
            commands::set_selection_pinned,
            commands::arm_recording,
            commands::start_armed_recording,
            commands::active_armed_recording,
            commands::read_capture_backdrop,
            commands::stop_sequence_recording,
            commands::cancel_sequence_recording,
            commands::active_sequence_session,
            commands::current_sequence_review,
            commands::read_sequence_frame_preview,
            commands::set_sequence_frame_removed,
            commands::copy_selected_frame_paths,
            commands::activate_sequence_frame,
            commands::stop_video_recording,
            commands::pause_video_recording,
            commands::resume_video_recording,
            commands::cancel_video_recording,
            commands::active_video_session,
            commands::set_video_audio_muted,
            commands::video_audio_sources,
            commands::current_video_result,
            commands::copy_video_path,
            commands::open_video_folder,
            commands::current_asset,
            commands::read_asset_preview,
            commands::save_edited_asset,
            commands::copy_asset_path,
            commands::copy_asset_image,
            commands::set_asset_kept,
            commands::open_asset_folder,
            commands::list_history,
            commands::open_history_item,
            commands::copy_history_item_paths,
            commands::set_history_item_kept,
            commands::set_history_item_trashed,
            commands::save_history_item_permanently,
            commands::set_history_items_trashed,
            commands::empty_history_trash,
            commands::read_history_item_preview,
            commands::read_history_frame_image,
            commands::open_history_item_folder,
            commands::get_storage_settings,
            commands::save_storage_settings,
            commands::get_hotkey_settings,
            commands::save_hotkey_settings,
            commands::account_state,
            commands::account_sign_in,
            commands::account_sign_out,
            commands::open_aioson_url,
            commands::get_autostart_state,
            commands::set_autostart_enabled,
            commands::runtime_snapshot,
        ])
        .setup(|app| {
            create_prewarmed_windows(app)?;
            create_tray(app)?;
            prewarm_primary_capture(app);
            // A sessao gravada e lida do disco antes de qualquer rede: o app sobe
            // pronto mesmo offline e so depois confirma a credencial.
            account::restore(app.handle());
            autostart::ensure_first_run_registration(app.handle());
            let _ = commands::initialize_persistence(app.handle());
            commands::register_persisted_shortcuts(app);
            let _ = refresh_tray(app.handle());
            account::confirm_restored_session(app.handle());
            // Abrir o app manualmente apresenta a janela principal; subir pelo
            // autostart nao apresenta janela nenhuma.
            if !autostart::launched_from_autostart() {
                let _ = show_editor(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if window.label() == "capture" {
                    let state = window.state::<RuntimeState>();
                    if state.coordinator.phase().ok() == Some(CoordinatorPhase::Recording) {
                        state.signal_active_recording(RECORDING_CANCEL);
                    } else {
                        let _ = cancel_selection(window.app_handle());
                    }
                } else if window.label() == "recording" {
                    let state = window.state::<RuntimeState>();
                    let phase = state.coordinator.phase().unwrap_or(CoordinatorPhase::Idle);
                    match recording_close_action(phase) {
                        RecordingCloseAction::Disarm => {
                            let _ = cancel_selection(window.app_handle());
                        }
                        RecordingCloseAction::Stop => {
                            state.signal_active_recording(RECORDING_STOP);
                        }
                    }
                } else {
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("Aioson Capture failed to start");
}

fn create_prewarmed_windows(app: &App) -> tauri::Result<()> {
    let editor = WebviewWindowBuilder::new(
        app,
        "editor",
        WebviewUrl::App("index.html?surface=editor".into()),
    )
    .title("Aioson Capture")
    .inner_size(1120.0, 760.0)
    .min_inner_size(500.0, 640.0)
    .resizable(true)
    // A janela principal desenha a propria barra de titulo (`src/chrome.ts`) para
    // que captura, sequencia e video fiquem sempre visiveis ao lado dos
    // controles de janela. Decisao consciente do dono do produto: o Snap Layouts
    // do Windows 11 vive no botao maximizar nativo e nao sobrevive a isso.
    // Arrastar, duplo clique e os tres controles passam a ser nossos —
    // `commands::window_*`. A borda de redimensionamento continua nativa porque a
    // janela segue `resizable(true)`.
    .decorations(false)
    .visible(false)
    .build()?;

    let launcher = WebviewWindowBuilder::new(
        app,
        "launcher",
        WebviewUrl::App("index.html?surface=launcher".into()),
    )
    .title("Aioson Capture")
    // Três modos lado a lado: com a largura anterior o terceiro cartão ficaria
    // estreito demais para o rótulo e o acelerador caberem na mesma linha.
    .inner_size(560.0, 186.0)
    .resizable(false)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .visible(false)
    .build()?;

    let capture = WebviewWindowBuilder::new(
        app,
        "capture",
        WebviewUrl::App("index.html?surface=capture".into()),
    )
    .title("Selecionar região")
    .inner_size(800.0, 600.0)
    .resizable(false)
    .decorations(false)
    // Sem sombra: com ela o Windows recua a área cliente de uma janela sem
    // decoração (8 px dos lados, 1 px em cima) e o overlay ficava deslocado do
    // display, invadindo o monitor vizinho e desalinhando a região selecionada.
    .shadow(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .transparent(true)
    .visible(false)
    .build()?;

    let recording = WebviewWindowBuilder::new(
        app,
        "recording",
        WebviewUrl::App("index.html?surface=recording".into()),
    )
    .title("Gravando região")
    .inner_size(620.0, 92.0)
    .resizable(false)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .transparent(true)
    .visible(false)
    .build()?;

    let _ = editor.set_content_protected(true);
    let _ = launcher.set_content_protected(true);
    let _ = capture.set_content_protected(true);
    let _ = recording.set_content_protected(true);
    Ok(())
}

fn prewarm_primary_capture(app: &App) {
    #[cfg(target_os = "windows")]
    if let Ok(Some(monitor)) = app.primary_monitor() {
        let position = monitor.position();
        let size = monitor.size();
        prewarm_capture_target(PhysicalRect {
            x: position.x,
            y: position.y,
            width: size.width,
            height: size.height,
        });
    }
}

fn prewarm_capture_target(region: PhysicalRect) {
    #[cfg(target_os = "windows")]
    tauri::async_runtime::spawn_blocking(move || {
        let _ = crate::capture::windows_dxgi::prewarm(region);
    });
}

/// Como o tray se apresenta para um estado de sessao. O app tem uma unica arte de
/// icone (`icons/tray-icon.png`), entao o estado e comunicado por tooltip e menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayPresentation {
    pub tooltip: String,
    pub open_label: String,
}

pub fn tray_presentation(session: SessionState) -> TrayPresentation {
    match session {
        SessionState::Connected => TrayPresentation {
            tooltip: "Aioson Capture — pronto".to_string(),
            open_label: "Abrir Aioson Capture".to_string(),
        },
        SessionState::SignedOut => TrayPresentation {
            tooltip: "Aioson Capture — sem sessão".to_string(),
            open_label: "Entrar na conta AIOSON".to_string(),
        },
        SessionState::Revoked => TrayPresentation {
            tooltip: "Aioson Capture — sessão encerrada".to_string(),
            open_label: "Entrar na conta AIOSON".to_string(),
        },
    }
}

fn create_tray(app: &App) -> tauri::Result<()> {
    let icon = Image::from_bytes(include_bytes!("../icons/tray-icon.png"))?;
    let presentation = tray_presentation(SessionState::default());

    TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip(&presentation.tooltip)
        .menu(&tray_menu(app.handle(), &presentation)?)
        .on_menu_event(|app, event| {
            if let Some(mode) = tray_capture_mode(event.id().as_ref()) {
                let _ = begin_selection(app, mode);
            } else if event.id() == "open" {
                let _ = show_editor(app);
            } else if event.id() == "exit" {
                let _ = app.global_shortcut().unregister_all();
                app.exit(0);
            }
        })
        .on_tray_icon_event(|tray, event| {
            // Clique direto no ícone abre a janela principal (AC-TRAY-03); o menu
            // de contexto continua sendo o botão direito.
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = show_editor(tray.app_handle());
            }
        })
        .build(app)?;

    // O tray acompanha o estado da conta sem que o módulo de conta precise
    // conhecer a bandeja.
    let handle = app.handle().clone();
    app.listen(account::ACCOUNT_CHANGED_EVENT, move |_| {
        let _ = refresh_tray(&handle);
    });
    Ok(())
}

/// Modo de captura aberto por um item do menu da bandeja. "Capturar região" usa
/// o mesmo `begin_selection(Screenshot)` do atalho e do launcher, então a região
/// ajustável é a mesma nas três entradas (AC-adjustable-selection-02).
fn tray_capture_mode(item_id: &str) -> Option<CaptureMode> {
    match item_id {
        "capture" => Some(CaptureMode::Screenshot),
        "recording" => Some(CaptureMode::Recording),
        _ => None,
    }
}

fn tray_menu<R: Runtime>(
    app: &AppHandle<R>,
    presentation: &TrayPresentation,
) -> tauri::Result<Menu<R>> {
    let capture = MenuItem::with_id(app, "capture", "Capturar região", true, None::<&str>)?;
    let recording = MenuItem::with_id(app, "recording", "Gravar 30 s", true, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", &presentation.open_label, true, None::<&str>)?;
    let exit = MenuItem::with_id(app, "exit", "Sair", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    Menu::with_items(app, &[&capture, &recording, &open, &separator, &exit])
}

pub fn refresh_tray<R: Runtime>(app: &AppHandle<R>) -> AppResult<()> {
    let Some(tray) = app.tray_by_id("main") else {
        return Ok(());
    };
    let session = account::state(app)
        .map(|state| state.session)
        .unwrap_or_default();
    let presentation = tray_presentation(session);
    tray.set_tooltip(Some(&presentation.tooltip))?;
    tray.set_menu(Some(tray_menu(app, &presentation)?))?;
    Ok(())
}

pub fn show_launcher<R: Runtime>(app: &AppHandle<R>, preferred_mode: &str) -> AppResult<()> {
    let state = app.state::<RuntimeState>();
    match state.coordinator.phase()? {
        CoordinatorPhase::Selecting | CoordinatorPhase::Armed | CoordinatorPhase::Recording => {
            return focus_active(app);
        }
        CoordinatorPhase::Idle | CoordinatorPhase::Review => {}
    }
    let launcher = required_window(app, "launcher")?;
    position_launcher_under_cursor(&launcher)?;
    launcher.show()?;
    launcher.set_focus()?;
    launcher.emit(
        "launcher-opened",
        serde_json::json!({ "preferredMode": preferred_mode }),
    )?;
    Ok(())
}

pub fn hide_launcher<R: Runtime>(app: &AppHandle<R>) -> AppResult<()> {
    required_window(app, "launcher")?.hide()?;
    Ok(())
}

pub fn begin_selection<R: Runtime>(
    app: &AppHandle<R>,
    mode: CaptureMode,
) -> AppResult<CaptureSelectionContext> {
    open_selection(app, mode, false)
}

/// Atalho "Selecionar e escolher": a mesma seleção congelada do print, sem
/// pedir modo antes. A barra da região marcada oferece Copiar, Salvar, 30 s e
/// Vídeo (CAP-select-then-choose-entry). Com outra operação ativa, só traz a
/// superfície dela para a frente, como `begin_selection`.
pub fn begin_choice_selection<R: Runtime>(
    app: &AppHandle<R>,
) -> AppResult<CaptureSelectionContext> {
    open_selection(app, CaptureMode::Screenshot, true)
}

fn open_selection<R: Runtime>(
    app: &AppHandle<R>,
    mode: CaptureMode,
    choose_mode: bool,
) -> AppResult<CaptureSelectionContext> {
    let state = app.state::<RuntimeState>();
    match state.coordinator.request_selection()? {
        StartDecision::FocusExisting(CoordinatorPhase::Selecting) => {
            focus_active(app)?;
            if let Some(selection) = state.active_selection()? {
                return Ok(selection);
            }
            state.coordinator.cancel_selection()?;
            return Err(AppError::internal(
                "A seleção ativa perdeu a referência do display.",
            ));
        }
        StartDecision::FocusExisting(_) => {
            focus_active(app)?;
            return Err(AppError::new(
                "capture_busy",
                "Já existe uma operação de captura ativa.",
                true,
            ));
        }
        StartDecision::Started => {}
    }
    let epoch = state.bump_selection_epoch();

    let setup = (|| -> AppResult<CaptureSelectionContext> {
        let target = display_under_cursor(app)?;
        let display_count = enumerate_display_targets(app)
            .map(|targets| targets.len().max(1))
            .unwrap_or(1);
        // Antes de qualquer janela mudar de foco: menus e tooltips abertos ainda
        // estão na tela e entram na imagem congelada.
        let (backdrop, capture_notes) = capture_backdrop(app, &target);
        let selection = CaptureSelectionContext {
            mode,
            target: target.clone(),
            display_count,
            backdrop,
            capture_notes,
            choose_mode,
        };
        let editor = required_window(app, "editor")?;
        state.set_restore_editor(editor.is_visible().unwrap_or(false))?;
        editor.hide()?;
        required_window(app, "launcher")?.hide()?;
        // Um "Copiado" ainda na tela sairia por cima do novo overlay.
        required_window(app, "recording")?.hide()?;
        state.set_active_selection(Some(selection.clone()))?;

        let capture = required_window(app, "capture")?;
        place_capture_window(&capture, &target)?;
        // O contexto sai antes de a janela aparecer: o overlay já troca a imagem
        // congelada anterior pela nova enquanto o Windows a exibe.
        capture.emit("capture-context", &selection)?;
        capture.show()?;
        capture.set_focus()?;
        prewarm_capture_target(target.bounds());
        Ok(selection)
    })();

    match setup {
        Ok(selection) => {
            if selection.display_count > 1 {
                spawn_display_follow(app, epoch);
            }
            Ok(selection)
        }
        Err(error) => {
            let _ = required_window(app, "capture").and_then(|window| {
                window.hide()?;
                Ok(())
            });
            let _ = state.set_active_selection(None);
            let _ = state.set_backdrop(None);
            let _ = state.coordinator.cancel_selection();
            if state.take_restore_editor().unwrap_or(false) {
                let _ = show_editor(app);
            }
            Err(error)
        }
    }
}

/// O que o atalho global de um modo com duração faz no estado atual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurationHotkeyAction {
    Stop,
    StartArmed,
    /// A seleção "Selecionar e escolher" está aberta: o overlay vem para a
    /// frente e escolhe o modo da tecla sobre a região marcada. Sem região
    /// marcada, ou com outra ação em andamento, ele só fica na frente
    /// (AC-select-then-choose-06).
    ChooseOnRegion,
    /// Abre a seleção do modo. Com outra operação ativa, `begin_selection` só
    /// traz o painel dela para a frente (BR-video-recording-21).
    BeginSelection,
}

/// A mesma tecla seleciona, inicia e para a gravação do seu modo: durante a
/// captura o painel pode estar atrás de outra janela e os botões fora de
/// alcance (BR-video-recording-09 e BR-video-recording-19). A tecla de um
/// modo nunca inicia nem para a região ou a gravação do outro.
///
/// `choice_open` é a seleção aberta pelo atalho do fluxo de escolha. Com a
/// barra do print aberta ele é `false`, e a tecla continua só trazendo o
/// overlay para a frente (AC-select-then-choose-10).
pub fn duration_hotkey_action(
    mode: CaptureMode,
    recording_active: bool,
    armed_mode: Option<CaptureMode>,
    choice_open: bool,
) -> DurationHotkeyAction {
    if recording_active {
        DurationHotkeyAction::Stop
    } else if armed_mode == Some(mode) {
        DurationHotkeyAction::StartArmed
    } else if choice_open {
        DurationHotkeyAction::ChooseOnRegion
    } else {
        DurationHotkeyAction::BeginSelection
    }
}

/// A seleção ativa é a do atalho "Selecionar e escolher".
fn choice_open(state: &RuntimeState) -> bool {
    state.coordinator.phase().ok() == Some(CoordinatorPhase::Selecting)
        && state
            .active_selection()
            .ok()
            .flatten()
            .is_some_and(|selection| selection.choose_mode)
}

/// `Ctrl+Shift+5/6` com a seleção do fluxo aberta: traz o overlay para a frente
/// e pede a escolha do modo. O overlay arma só com a região marcada e livre,
/// pelo mesmo caminho do clique; o backend recusa um segundo armado
/// (RULE-select-then-choose-03).
fn choose_on_region<R: Runtime>(app: &AppHandle<R>, mode: CaptureMode) -> AppResult<()> {
    focus_active(app)?;
    app.emit_to(
        "capture",
        "capture-choose-mode",
        serde_json::json!({ "mode": mode }),
    )?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingCloseAction {
    Disarm,
    Stop,
}

/// Fechar o painel (Alt+F4) com a região armada desarma como Esc, sem arquivo
/// (AC-video-recording-26); durante a gravação, para e entrega o que já foi
/// gravado.
pub fn recording_close_action(phase: CoordinatorPhase) -> RecordingCloseAction {
    if phase == CoordinatorPhase::Armed {
        RecordingCloseAction::Disarm
    } else {
        RecordingCloseAction::Stop
    }
}

fn armed_mode(state: &RuntimeState) -> Option<CaptureMode> {
    if state.coordinator.phase().ok()? != CoordinatorPhase::Armed {
        return None;
    }
    state.armed().ok().flatten().map(|armed| armed.mode)
}

/// Captura o display inteiro para servir de fundo opaco ao overlay.
///
/// Falhar aqui não impede a seleção: o overlay volta ao fundo transparente de
/// antes e o screenshot volta a ser capturado ao confirmar. As notas de área
/// protegida só existem junto da imagem: sem ela, não há onde mostrá-las.
fn capture_backdrop<R: Runtime>(
    app: &AppHandle<R>,
    target: &CaptureTarget,
) -> (Option<BackdropInfo>, CaptureNotes) {
    let state = app.state::<RuntimeState>();
    let Ok((mut frame, notes)) = capture::capture_frame_with_notes(target.bounds()) else {
        let _ = state.set_backdrop(None);
        return (None, CaptureNotes::default());
    };
    if frame.width != target.width || frame.height != target.height {
        let _ = state.set_backdrop(None);
        return (None, CaptureNotes::default());
    }
    // O alfa do Desktop Duplication não é garantido; um pixel com alfa zero
    // deixaria o fundo vazado justamente onde ele precisa ser opaco.
    for pixel in frame.pixels.chunks_exact_mut(4) {
        pixel[3] = u8::MAX;
    }
    let info = BackdropInfo {
        id: state.next_backdrop_id(),
        width: frame.width,
        height: frame.height,
    };
    let _ = state.set_backdrop(Some(SelectionBackdrop {
        id: info.id,
        target_id: target.id.clone(),
        frame: Arc::new(frame),
    }));
    (Some(info), notes)
}

/// Posiciona o overlay para que a **área cliente** cubra exatamente o display.
///
/// Repetido de propósito: ao cruzar para um monitor com outro DPI, o Windows
/// redimensiona a janela no meio do movimento (`WM_DPICHANGED`), e só a segunda
/// aplicação — já no monitor de destino — garante o tamanho físico exato. Depois
/// a posição da área cliente é conferida: qualquer borda que o Windows ainda
/// reserve em volta dela é compensada, porque cada pixel do overlay precisa cair
/// sobre o pixel do display que ele representa.
fn place_capture_window<R: Runtime>(capture: &WebviewWindow<R>, target: &CaptureTarget) -> AppResult<()> {
    for _ in 0..2 {
        capture.set_position(PhysicalPosition::new(target.origin_x, target.origin_y))?;
        capture.set_size(PhysicalSize::new(target.width, target.height))?;
    }
    if let (Ok(inner), Ok(outer)) = (capture.inner_position(), capture.outer_position()) {
        let (dx, dy) = client_offset(inner.x, inner.y, target);
        if dx != 0 || dy != 0 {
            capture.set_position(PhysicalPosition::new(outer.x - dx, outer.y - dy))?;
        }
    }
    Ok(())
}

/// Quanto a área cliente está deslocada da origem do display.
pub fn client_offset(inner_x: i32, inner_y: i32, target: &CaptureTarget) -> (i32, i32) {
    (
        inner_x.saturating_sub(target.origin_x),
        inner_y.saturating_sub(target.origin_y),
    )
}

pub fn cancel_selection<R: Runtime>(app: &AppHandle<R>) -> AppResult<()> {
    let state = app.state::<RuntimeState>();
    if state.capture_in_flight()? {
        return Err(AppError::new(
            "capture_busy",
            "A captura atual ainda está sendo materializada.",
            true,
        ));
    }
    required_window(app, "capture")?.hide()?;
    required_window(app, "recording")?.hide()?;
    region_frame::hide(app);
    state.coordinator.cancel_selection()?;
    state.set_selection_pinned(false);
    state.set_active_selection(None)?;
    state.set_backdrop(None)?;
    state.set_armed(None)?;
    app.emit("recording-disarmed", serde_json::json!({}))?;
    if state.take_restore_editor()? {
        show_editor(app)?;
    }
    Ok(())
}

pub fn restore_selection_window<R: Runtime>(app: &AppHandle<R>) -> AppResult<()> {
    let state = app.state::<RuntimeState>();
    let selection = state
        .active_selection()?
        .ok_or_else(|| AppError::internal("A seleção ativa perdeu a referência do display."))?;
    let target = &selection.target;
    let capture = required_window(app, "capture")?;
    place_capture_window(&capture, target)?;
    // Sem reemitir `capture-context`: o overlay já tem este contexto, e um
    // contexto novo descartaria a região marcada que falhou ao salvar
    // (AC-adjustable-selection-15).
    capture.show()?;
    capture.set_focus()?;
    Ok(())
}

/// Armar pela barra "Selecionar e escolher" falhou ao mostrar a moldura e o
/// painel: nada foi gravado, a região sai de `armed` e o overlay volta com a
/// imagem congelada e a região ainda marcada (AC-select-then-choose-08). O
/// motivo vai de volta para a barra pelo erro do próprio comando.
pub fn return_to_choice<R: Runtime>(app: &AppHandle<R>) {
    let state = app.state::<RuntimeState>();
    let _ = state.coordinator.return_to_selecting();
    let _ = state.set_armed(None);
    region_frame::hide(app);
    if let Some(recording) = app.get_webview_window("recording") {
        let _ = recording.hide();
    }
    let _ = restore_selection_window(app);
}

/// Tamanho com que a janela `recording` nasce, o dos HUDs de gravação.
const RECORDING_HUD_SIZE: LogicalSize<f64> = LogicalSize::new(620.0, 92.0);
/// O "Copiado" mostra o caminho inteiro e as duas dicas de colar.
const COPIED_TOAST_SIZE: LogicalSize<f64> = LogicalSize::new(400.0, 148.0);
/// Mesmo tempo do protótipo (`#/copiado`).
const COPIED_TOAST_DURATION: std::time::Duration = std::time::Duration::from_millis(4_500);

/// Copiar terminou: a seleção fecha como no cancelamento (o editor volta se
/// estava aberto) e o "Copiado" aparece perto da região.
pub fn finish_copied_selection<R: Runtime>(
    app: &AppHandle<R>,
    target: &CaptureTarget,
    region: PhysicalRect,
    asset: &CaptureAsset,
) -> AppResult<()> {
    let state = app.state::<RuntimeState>();
    required_window(app, "capture")?.hide()?;
    if state.take_restore_editor()? {
        show_editor(app)?;
    }
    let quoted = crate::clipboard::quote_absolute_path(std::path::Path::new(&asset.path))?;
    show_copied_toast(app, target, region, &quoted)
}

/// Painel "Copiado" na janela `recording`, que já é excluída das capturas.
/// Aparece sem tomar o foco: o Ctrl+V seguinte vai para o terminal ou chat em
/// que o operador estava, não para o painel.
pub fn show_copied_toast<R: Runtime>(
    app: &AppHandle<R>,
    target: &CaptureTarget,
    region: PhysicalRect,
    quoted_path: &str,
) -> AppResult<()> {
    let recording = required_window(app, "recording")?;
    place_recording_window(&recording, target, region, COPIED_TOAST_SIZE)?;
    app.emit_to(
        "recording",
        "capture-copied",
        serde_json::json!({ "quotedPath": quoted_path }),
    )?;
    show_without_focus(app, &recording)?;

    // Some sozinho, a menos que outra seleção ou gravação já tenha assumido a
    // janela nesse meio-tempo.
    let epoch = app.state::<RuntimeState>().selection_epoch();
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(COPIED_TOAST_DURATION);
        let state = handle.state::<RuntimeState>();
        let idle = matches!(
            state.coordinator.phase(),
            Ok(CoordinatorPhase::Idle | CoordinatorPhase::Review)
        );
        if idle && state.selection_epoch() == epoch {
            if let Some(window) = handle.get_webview_window("recording") {
                let _ = window.hide();
            }
        }
    });
    Ok(())
}

fn show_without_focus<R: Runtime>(app: &AppHandle<R>, window: &WebviewWindow<R>) -> AppResult<()> {
    // Na thread principal, depois do tamanho e da posição já enfileirados: a
    // janela aparece no lugar certo e sem ativar.
    #[cfg(target_os = "windows")]
    if let Ok(handle) = window.hwnd() {
        let raw = handle.0 as isize;
        app.run_on_main_thread(move || {
            use windows::Win32::{
                Foundation::HWND,
                UI::WindowsAndMessaging::{SW_SHOWNOACTIVATE, ShowWindow},
            };
            // SAFETY: a janela `recording` vive enquanto o app vive.
            let _ = unsafe { ShowWindow(HWND(raw as _), SW_SHOWNOACTIVATE) };
        })?;
    }
    #[cfg(not(target_os = "windows"))]
    let _ = app;
    // O tao guarda a visibilidade num flag próprio: sem este `show()` um
    // `hide()` posterior seria ignorado. Com a janela já visível, o SW_SHOW
    // dele não faz nada e o foco fica onde estava.
    window.show()?;
    Ok(())
}

/// Região armada: o overlay de seleção sai, a moldura verde marca a região e o
/// painel oferece Iniciar. Nada cobre a tela, então o operador pode clicar e
/// preparar o conteúdo antes de começar a gravar.
pub fn show_armed_surfaces<R: Runtime>(app: &AppHandle<R>, armed: &ArmedRecording) -> AppResult<()> {
    required_window(app, "capture")?.hide()?;
    region_frame::show(
        app,
        armed.region,
        armed.target.bounds(),
        armed.target.scale_factor,
        FrameTone::Armed,
    );
    let recording = required_window(app, "recording")?;
    if !recording.is_visible().unwrap_or(false) {
        place_recording_window(&recording, &armed.target, armed.region, RECORDING_HUD_SIZE)?;
    }
    recording.show()?;
    recording.set_focus()?;
    Ok(())
}

pub fn show_recording_surfaces<R: Runtime>(
    app: &AppHandle<R>,
    target: &CaptureTarget,
    region: PhysicalRect,
) -> AppResult<()> {
    required_window(app, "capture")?.hide()?;
    region_frame::show(app, region, target.bounds(), target.scale_factor, FrameTone::Recording);

    // O painel já está na tela desde a região armada; se o operador o arrastou
    // para longe, ele fica onde foi deixado.
    let recording = required_window(app, "recording")?;
    if !recording.is_visible().unwrap_or(false) {
        place_recording_window(&recording, target, region, RECORDING_HUD_SIZE)?;
    }
    recording.show()?;
    Ok(())
}

/// Esconde ou volta a mostrar o que é do app durante a sondagem, quando o
/// sistema não aceita excluir as janelas da captura.
pub fn set_recording_chrome_visible<R: Runtime>(app: &AppHandle<R>, visible: bool) {
    if let Some(window) = app.get_webview_window("recording") {
        if visible {
            let _ = window.show();
        } else {
            let _ = window.hide();
        }
    }
    region_frame::set_visible(app, visible);
}

/// Superfícies da gravação de vídeo: a moldura da região e o HUD.
///
/// A janela `recording` volta a aparecer aqui: sem ela o operador não teria como
/// parar a não ser pelo atalho, e Cancelar não teria gesto nenhum
/// (AC-video-recording-10). Ela só é exibida quando o sistema aceitou excluí-la
/// da captura — caso contrário o próprio HUD apareceria dentro do vídeo, o que
/// RULE-video-recording-07 proíbe.
pub fn show_video_surfaces<R: Runtime>(
    app: &AppHandle<R>,
    chrome_excluded: bool,
    target: &CaptureTarget,
    region: PhysicalRect,
) -> AppResult<()> {
    required_window(app, "capture")?.hide()?;
    let recording = required_window(app, "recording")?;
    if !chrome_excluded {
        // Sem exclusão o painel e a moldura sairiam no vídeo; resta o atalho.
        recording.hide()?;
        region_frame::hide(app);
        return Ok(());
    }
    region_frame::show(app, region, target.bounds(), target.scale_factor, FrameTone::Recording);
    if !recording.is_visible().unwrap_or(false) {
        place_recording_window(&recording, target, region, RECORDING_HUD_SIZE)?;
    }
    recording.show()?;
    Ok(())
}

pub fn hide_recording_surfaces<R: Runtime>(app: &AppHandle<R>) -> AppResult<()> {
    let recording = required_window(app, "recording")?;
    let capture = required_window(app, "capture")?;
    recording.hide()?;
    capture.hide()?;
    region_frame::hide(app);
    Ok(())
}

pub fn show_editor<R: Runtime>(app: &AppHandle<R>) -> AppResult<()> {
    let editor = required_window(app, "editor")?;
    editor.center()?;
    editor.show()?;
    editor.set_focus()?;
    Ok(())
}

/// Destino de um relancamento do executavel com o app ja residente. Sem sessao
/// ativa o launcher de captura nao ajuda: quem relancou precisa da janela
/// principal para entrar na conta.
pub fn relaunch_target<R: Runtime>(app: &AppHandle<R>) -> AppResult<()> {
    let connected = account::state(app)
        .map(|state| state.session == SessionState::Connected)
        .unwrap_or(false);
    if connected {
        return focus_active_or_launcher(app);
    }
    show_editor(app)
}

pub fn focus_active_or_launcher<R: Runtime>(app: &AppHandle<R>) -> AppResult<()> {
    let phase = app.state::<RuntimeState>().coordinator.phase()?;
    match phase {
        CoordinatorPhase::Selecting | CoordinatorPhase::Armed | CoordinatorPhase::Recording => {
            focus_active(app)
        }
        CoordinatorPhase::Review => show_editor(app),
        CoordinatorPhase::Idle => show_launcher(app, "screenshot"),
    }
}

/// Janela que representa a operação ativa. Com a região armada é o painel com
/// Iniciar: outra entrada de captura o traz para a frente em vez de abrir uma
/// seleção por cima (BR-video-recording-21).
pub fn active_surface(phase: CoordinatorPhase) -> &'static str {
    match phase {
        CoordinatorPhase::Selecting => "capture",
        CoordinatorPhase::Armed | CoordinatorPhase::Recording => "recording",
        CoordinatorPhase::Review => "editor",
        CoordinatorPhase::Idle => "launcher",
    }
}

fn focus_active<R: Runtime>(app: &AppHandle<R>) -> AppResult<()> {
    let state = app.state::<RuntimeState>();
    let phase = state.coordinator.phase()?;
    if phase == CoordinatorPhase::Selecting && state.capture_in_flight()? {
        return Ok(());
    }
    let window = required_window(app, active_surface(phase))?;
    window.show()?;
    window.set_focus()?;
    Ok(())
}

#[cfg(target_os = "windows")]
fn cursor_monitor_target<R: Runtime>(_app: &AppHandle<R>) -> AppResult<CaptureTarget> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONULL, MonitorFromPoint};
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

    // Tao's cross-platform cursor/monitor lookup misdetects the active display on
    // mixed-DPI multi-monitor setups (e.g. an FHD + 4K pair); raw Win32 calls are
    // exact regardless of per-monitor scaling, mirroring the DXGI backend's own
    // adapter/output enumeration for the same reliability reason.
    let mut point = POINT::default();
    unsafe { GetCursorPos(&mut point) }
        .map_err(|_| AppError::capture_unavailable("A posição do cursor não pôde ser lida."))?;

    let monitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONULL) };
    if monitor.is_invalid() {
        return Err(AppError::capture_unavailable(
            "Nenhum display contém o cursor.",
        ));
    }
    target_from_monitor(monitor)
}

#[cfg(target_os = "windows")]
fn target_from_monitor(
    monitor: windows::Win32::Graphics::Gdi::HMONITOR,
) -> AppResult<CaptureTarget> {
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITORINFOEXW};
    use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize =
        u32::try_from(std::mem::size_of::<MONITORINFOEXW>()).unwrap_or_default();
    unsafe { GetMonitorInfoW(monitor, std::ptr::addr_of_mut!(info).cast()) }
        .ok()
        .map_err(|_| {
            AppError::capture_unavailable("As informações do display não puderam ser lidas.")
        })?;

    let mut dpi_x = 0_u32;
    let mut dpi_y = 0_u32;
    unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) }
        .map_err(|_| AppError::capture_unavailable("O DPI do display não pôde ser lido."))?;
    let scale_factor = f64::from(dpi_x) / 96.0;
    if !scale_factor.is_finite() || scale_factor <= 0.0 {
        return Err(AppError::capture_unavailable(
            "O display retornou uma escala de DPI inválida.",
        ));
    }

    let rect = info.monitorInfo.rcMonitor;
    let width = u32::try_from(rect.right - rect.left).map_err(|_| {
        AppError::capture_unavailable("O driver retornou uma largura de display inválida.")
    })?;
    let height = u32::try_from(rect.bottom - rect.top).map_err(|_| {
        AppError::capture_unavailable("O driver retornou uma altura de display inválida.")
    })?;
    let name = String::from_utf16_lossy(&info.szDevice);
    let name = name.trim_end_matches('\u{0}');
    let name = if name.is_empty() {
        "Display".to_string()
    } else {
        name.to_string()
    };

    Ok(CaptureTarget {
        id: format!(
            "{}:{}:{}:{}x{}",
            name, rect.left, rect.top, width, height
        ),
        name,
        origin_x: rect.left,
        origin_y: rect.top,
        width,
        height,
        scale_factor,
    })
}

#[cfg(not(target_os = "windows"))]
fn cursor_monitor_target<R: Runtime>(app: &AppHandle<R>) -> AppResult<CaptureTarget> {
    let launcher = required_window(app, "launcher")?;
    let cursor = launcher.cursor_position()?;
    let monitor = launcher
        .monitor_from_point(cursor.x, cursor.y)?
        .ok_or_else(|| AppError::capture_unavailable("Nenhum display contém o cursor."))?;
    let position = monitor.position();
    let size = monitor.size();
    let name = monitor
        .name()
        .cloned()
        .unwrap_or_else(|| "Display".to_string());
    let scale_factor = monitor.scale_factor();
    if !scale_factor.is_finite() || scale_factor <= 0.0 {
        return Err(AppError::capture_unavailable(
            "O display retornou uma escala de DPI inválida.",
        ));
    }
    Ok(CaptureTarget {
        id: format!(
            "{}:{}:{}:{}x{}",
            name, position.x, position.y, size.width, size.height
        ),
        name,
        origin_x: position.x,
        origin_y: position.y,
        width: size.width,
        height: size.height,
        scale_factor,
    })
}

fn display_under_cursor<R: Runtime>(app: &AppHandle<R>) -> AppResult<CaptureTarget> {
    cursor_monitor_target(app)
}

#[cfg(target_os = "windows")]
fn enumerate_display_targets<R: Runtime>(_app: &AppHandle<R>) -> AppResult<Vec<CaptureTarget>> {
    use windows::Win32::Foundation::{LPARAM, RECT, TRUE};
    use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR};
    use windows::core::BOOL;

    unsafe extern "system" fn collect(
        monitor: HMONITOR,
        _dc: HDC,
        _clip: *mut RECT,
        data: LPARAM,
    ) -> BOOL {
        let monitors = unsafe { &mut *(data.0 as *mut Vec<HMONITOR>) };
        monitors.push(monitor);
        TRUE
    }

    // Mesmo racional Win32 cru de `cursor_monitor_target`: a enumeração precisa
    // das coordenadas físicas exatas em setups com DPI misto.
    let mut monitors: Vec<HMONITOR> = Vec::new();
    let listed = unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(std::ptr::addr_of_mut!(monitors) as isize),
        )
    };
    if !listed.as_bool() {
        return Err(AppError::capture_unavailable(
            "O Windows não enumerou os displays ativos.",
        ));
    }
    let mut targets = Vec::with_capacity(monitors.len());
    for monitor in monitors {
        targets.push(target_from_monitor(monitor)?);
    }
    sort_display_targets(&mut targets);
    Ok(targets)
}

#[cfg(not(target_os = "windows"))]
fn enumerate_display_targets<R: Runtime>(app: &AppHandle<R>) -> AppResult<Vec<CaptureTarget>> {
    let monitors = app.available_monitors().map_err(|_| {
        AppError::capture_unavailable("Os displays ativos não puderam ser enumerados.")
    })?;
    let mut targets = Vec::with_capacity(monitors.len());
    for monitor in monitors {
        let position = monitor.position();
        let size = monitor.size();
        let name = monitor
            .name()
            .cloned()
            .unwrap_or_else(|| "Display".to_string());
        let scale_factor = monitor.scale_factor();
        if !scale_factor.is_finite() || scale_factor <= 0.0 {
            continue;
        }
        targets.push(CaptureTarget {
            id: format!(
                "{}:{}:{}:{}x{}",
                name, position.x, position.y, size.width, size.height
            ),
            name,
            origin_x: position.x,
            origin_y: position.y,
            width: size.width,
            height: size.height,
            scale_factor,
        });
    }
    sort_display_targets(&mut targets);
    Ok(targets)
}

/// Ordena esquerda→direita e depois cima→baixo, para que o Tab percorra os
/// displays na ordem física em que o usuário os enxerga.
fn sort_display_targets(targets: &mut [CaptureTarget]) {
    targets.sort_by_key(|target| (target.origin_x, target.origin_y));
}

/// Puro para teste: o display seguinte na ordem visual, `None` quando não há
/// outro para onde ir. Um alvo desconhecido recomeça no primeiro display.
pub fn next_display_target(targets: &[CaptureTarget], current_id: &str) -> Option<CaptureTarget> {
    if targets.len() < 2 {
        return None;
    }
    match targets.iter().position(|target| target.id == current_id) {
        Some(index) => targets.get((index + 1) % targets.len()).cloned(),
        None => targets.first().cloned(),
    }
}

/// Move a seleção ativa para outro display: reposiciona o overlay, atualiza o
/// contexto compartilhado, reemite `capture-context` e reaquece o output DXGI.
pub fn retarget_selection<R: Runtime>(
    app: &AppHandle<R>,
    target: CaptureTarget,
) -> AppResult<CaptureSelectionContext> {
    let state = app.state::<RuntimeState>();
    if state.coordinator.phase()? != CoordinatorPhase::Selecting {
        return Err(AppError::new(
            "capture_state_changed",
            "A seleção deixou de ser a operação ativa.",
            true,
        ));
    }
    if state.capture_in_flight()? {
        return Err(AppError::new(
            "capture_busy",
            "A captura atual ainda está sendo materializada.",
            true,
        ));
    }
    let selection = state
        .active_selection()?
        .ok_or_else(|| AppError::internal("A seleção ativa perdeu a referência do display."))?;
    if selection.target.id == target.id {
        return Ok(selection);
    }
    // Outro display descarta a região marcada (AC-adjustable-selection-11).
    state.set_selection_pinned(false);
    // O overlay é excluído da captura, então o display de destino é fotografado
    // limpo mesmo com o overlay aberto no display de origem.
    let (backdrop, capture_notes) = capture_backdrop(app, &target);
    let selection = selection.moved_to(target.clone(), backdrop, capture_notes);

    let capture = required_window(app, "capture")?;
    state.set_active_selection(Some(selection.clone()))?;
    capture.emit("capture-context", &selection)?;
    place_capture_window(&capture, &target)?;
    capture.set_focus()?;
    prewarm_capture_target(target.bounds());
    Ok(selection)
}

pub fn cycle_selection_display<R: Runtime>(
    app: &AppHandle<R>,
) -> AppResult<CaptureSelectionContext> {
    let state = app.state::<RuntimeState>();
    let selection = state
        .active_selection()?
        .ok_or_else(|| AppError::internal("A seleção ativa perdeu a referência do display."))?;
    let targets = enumerate_display_targets(app)?;
    match next_display_target(&targets, &selection.target.id) {
        Some(next) => retarget_selection(app, next),
        None => Ok(selection),
    }
}

/// Segue o cursor entre displays durante a fase de seleção: quando ele cruza
/// para outro monitor sem arraste em andamento, o overlay muda junto. O disparo
/// é por borda — só a *mudança* de display do cursor reposiciona — para que uma
/// troca explícita via Tab não seja desfeita pela sondagem.
#[cfg(target_os = "windows")]
fn spawn_display_follow<R: Runtime>(app: &AppHandle<R>, epoch: u64) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};

    let app = app.clone();
    std::thread::spawn(move || {
        let mut cursor_display: Option<String> = None;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(120));
            let state = app.state::<RuntimeState>();
            if state.selection_epoch() != epoch {
                break;
            }
            if state.coordinator.phase().ok() != Some(CoordinatorPhase::Selecting) {
                break;
            }
            let Ok(in_flight) = state.capture_in_flight() else {
                break;
            };
            if in_flight {
                continue;
            }
            // Botão físico pressionado (esquerdo ou trocado): arraste em
            // andamento, o overlay não muda de display embaixo do usuário.
            let left = (unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON.0)) } as u16) & 0x8000 != 0;
            let right = (unsafe { GetAsyncKeyState(i32::from(VK_RBUTTON.0)) } as u16) & 0x8000 != 0;
            if left || right {
                continue;
            }
            let Ok(under_cursor) = cursor_monitor_target(&app) else {
                continue;
            };
            let previous = cursor_display.replace(under_cursor.id.clone());
            if should_follow_cursor(previous.as_deref(), &under_cursor.id, state.selection_pinned()) {
                let _ = retarget_selection(&app, under_cursor);
            }
        }
    });
}

#[cfg(not(target_os = "windows"))]
fn spawn_display_follow<R: Runtime>(_app: &AppHandle<R>, _epoch: u64) {}

/// O seguidor só troca de display quando o cursor *cruza* para outro monitor
/// e não há região marcada. O display sob o cursor continua sendo anotado com
/// a região marcada, então soltá-la não provoca um salto atrasado.
pub fn should_follow_cursor(previous: Option<&str>, under_cursor: &str, pinned: bool) -> bool {
    !pinned && previous.is_some_and(|id| id != under_cursor)
}

fn position_launcher_under_cursor<R: Runtime>(launcher: &WebviewWindow<R>) -> AppResult<()> {
    let target = cursor_monitor_target(launcher.app_handle())?;
    let scale = target.scale_factor;
    let width = (392.0 * scale).round() as i32;
    let height = (178.0 * scale).round() as i32;
    let monitor_width = i32::try_from(target.width).unwrap_or(width);
    let monitor_height = i32::try_from(target.height).unwrap_or(height);
    let x = target.origin_x + (monitor_width - width) / 2;
    let y = target.origin_y + (monitor_height - height) / 3;
    launcher.set_position(PhysicalPosition::new(x, y))?;
    Ok(())
}

fn place_recording_window<R: Runtime>(
    recording: &WebviewWindow<R>,
    target: &CaptureTarget,
    region: PhysicalRect,
    size: LogicalSize<f64>,
) -> AppResult<()> {
    recording.set_size(size)?;
    position_recording_hud(recording, target, region)
}

fn position_recording_hud<R: Runtime>(
    recording: &WebviewWindow<R>,
    target: &CaptureTarget,
    region: PhysicalRect,
) -> AppResult<()> {
    let size = recording.outer_size().unwrap_or(PhysicalSize::new(620, 92));
    let width = i32::try_from(size.width).unwrap_or(620);
    let height = i32::try_from(size.height).unwrap_or(92);
    let monitor_left = target.origin_x;
    let monitor_top = target.origin_y;
    let monitor_right =
        monitor_left.saturating_add(i32::try_from(target.width).unwrap_or(i32::MAX));
    let monitor_bottom =
        monitor_top.saturating_add(i32::try_from(target.height).unwrap_or(i32::MAX));
    let region_right = region
        .x
        .saturating_add(i32::try_from(region.width).unwrap_or(i32::MAX));
    let centered_x = region
        .x
        .saturating_add((region_right.saturating_sub(region.x) - width) / 2);
    let x = centered_x.clamp(
        monitor_left,
        monitor_right.saturating_sub(width).max(monitor_left),
    );
    let gap = 12;
    let above = region.y.saturating_sub(height).saturating_sub(gap);
    let below = region
        .y
        .saturating_add(i32::try_from(region.height).unwrap_or(i32::MAX))
        .saturating_add(gap);
    let y = if above >= monitor_top {
        above
    } else if below.saturating_add(height) <= monitor_bottom {
        below
    } else {
        monitor_top.saturating_add(gap)
    };
    recording.set_position(PhysicalPosition::new(x, y))?;
    Ok(())
}

fn required_window<R: Runtime>(app: &AppHandle<R>, label: &str) -> AppResult<WebviewWindow<R>> {
    app.get_webview_window(label)
        .ok_or_else(|| AppError::internal("Uma superfície pré-aquecida não está disponível."))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AC-SUBSCRIBER-GATE-AUTOSTART-TRAY-01: o tooltip distingue os estados com a
    /// arte de ícone única já existente, e com sessão ativa o menu fica idêntico
    /// ao comportamento atual.
    #[test]
    fn the_tray_tooltip_tells_the_states_apart() {
        let ready = tray_presentation(SessionState::Connected);
        let signed_out = tray_presentation(SessionState::SignedOut);
        let revoked = tray_presentation(SessionState::Revoked);

        assert_eq!(ready.tooltip, "Aioson Capture — pronto");
        assert_eq!(ready.open_label, "Abrir Aioson Capture");
        assert!(signed_out.tooltip.contains("sem sessão"));
        assert!(revoked.tooltip.contains("sessão encerrada"));

        let tooltips = [&ready.tooltip, &signed_out.tooltip, &revoked.tooltip];
        for tooltip in tooltips {
            assert!(tooltip.starts_with("Aioson Capture"));
        }
        assert_eq!(
            tooltips.iter().collect::<std::collections::HashSet<_>>().len(),
            3
        );
    }

    /// Sem sessão o item de abrir convida a entrar; a ação continua sendo a
    /// mesma janela principal.
    #[test]
    fn the_open_item_invites_signing_in_when_there_is_no_session() {
        assert_eq!(
            tray_presentation(SessionState::SignedOut).open_label,
            "Entrar na conta AIOSON"
        );
        assert_eq!(
            tray_presentation(SessionState::Revoked).open_label,
            tray_presentation(SessionState::SignedOut).open_label
        );
    }

    /// O estado inicial do tray, antes de qualquer leitura de disco, é "sem sessão".
    #[test]
    fn starts_from_the_signed_out_presentation() {
        assert_eq!(
            tray_presentation(SessionState::default()),
            tray_presentation(SessionState::SignedOut)
        );
    }

    fn display(id: &str, origin_x: i32, origin_y: i32) -> CaptureTarget {
        CaptureTarget {
            id: id.to_string(),
            name: id.to_string(),
            origin_x,
            origin_y,
            width: 1920,
            height: 1080,
            scale_factor: 1.0,
        }
    }

    #[test]
    fn tab_cycles_displays_in_visual_order_and_wraps() {
        let targets = vec![display("a", -1920, 0), display("b", 0, 0), display("c", 1920, 0)];

        assert_eq!(next_display_target(&targets, "a").map(|t| t.id), Some("b".into()));
        assert_eq!(next_display_target(&targets, "b").map(|t| t.id), Some("c".into()));
        assert_eq!(next_display_target(&targets, "c").map(|t| t.id), Some("a".into()));
    }

    #[test]
    fn a_single_display_has_nowhere_to_go() {
        assert_eq!(
            next_display_target(&[display("only", 0, 0)], "only"),
            None
        );
        assert_eq!(next_display_target(&[], "missing"), None);
    }

    /// O display ativo pode ter sido desconectado entre a seleção e o Tab; a
    /// troca recomeça no primeiro display em vez de falhar.
    #[test]
    fn an_unknown_target_falls_back_to_the_first_display() {
        let targets = vec![display("a", 0, 0), display("b", 1920, 0)];

        assert_eq!(
            next_display_target(&targets, "unplugged").map(|t| t.id),
            Some("a".into())
        );
    }

    /// Medido no Windows 11 com a sombra de janela sem decoração: a área cliente
    /// começava em (8, 1) de um display em (0, 0). O deslocamento é o que a
    /// janela precisa recuar para cada pixel do overlay cair no pixel certo.
    #[test]
    fn the_overlay_client_offset_is_measured_against_the_display_origin() {
        let primary = display("primary", 0, 0);
        let left = display("left", -1920, 0);

        assert_eq!(client_offset(8, 1, &primary), (8, 1));
        assert_eq!(client_offset(0, 0, &primary), (0, 0));
        assert_eq!(client_offset(-1912, 1, &left), (8, 1));
    }

    #[test]
    fn targets_sort_left_to_right_then_top_to_bottom() {
        let mut targets = vec![
            display("right", 1920, 0),
            display("upper-left", -1920, -1080),
            display("lower-left", -1920, 0),
            display("primary", 0, 0),
        ];

        sort_display_targets(&mut targets);
        let order: Vec<&str> = targets.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(order, ["upper-left", "lower-left", "primary", "right"]);
    }

    /// AC-adjustable-selection-11 / RULE-adjustable-selection-03: com a região
    /// marcada, o cursor cruzando para outro monitor não leva a seleção junto.
    #[test]
    fn a_marked_region_ignores_the_cursor_crossing_displays() {
        assert!(should_follow_cursor(Some("left"), "right", false));
        assert!(!should_follow_cursor(Some("left"), "right", true));
        assert!(!should_follow_cursor(Some("left"), "left", false));
        assert!(!should_follow_cursor(None, "right", false));
    }

    #[test]
    fn the_pinned_flag_starts_released_and_toggles() {
        let state = RuntimeState::default();
        assert!(!state.selection_pinned());
        state.set_selection_pinned(true);
        assert!(state.selection_pinned());
        state.set_selection_pinned(false);
        assert!(!state.selection_pinned());

        // Uma seleção nova nunca herda a região fixada da anterior.
        state.set_selection_pinned(true);
        state.bump_selection_epoch();
        assert!(!state.selection_pinned());
    }

    /// AC-adjustable-selection-22: com a região marcada, outra entrada do modo
    /// print traz a mesma seleção para a frente em vez de abrir uma segunda, e
    /// a região continua fixada.
    #[test]
    fn another_screenshot_trigger_focuses_the_marked_region() {
        let state = RuntimeState::default();
        assert_eq!(
            state.coordinator.request_selection().expect("first selection"),
            StartDecision::Started
        );
        state.set_selection_pinned(true);

        assert_eq!(
            state.coordinator.request_selection().expect("second trigger"),
            StartDecision::FocusExisting(CoordinatorPhase::Selecting)
        );
        assert!(state.selection_pinned());
        assert_eq!(active_surface(CoordinatorPhase::Selecting), "capture");
    }

    /// AC-adjustable-selection-02: "Capturar região" na bandeja abre o modo
    /// print, o mesmo que o atalho e o launcher passam a `begin_selection`; o
    /// item de 30 s continua no seu modo e os demais itens não abrem seleção.
    #[test]
    fn tray_capture_item_opens_the_screenshot_selection() {
        assert_eq!(tray_capture_mode("capture"), Some(CaptureMode::Screenshot));
        assert_eq!(tray_capture_mode("recording"), Some(CaptureMode::Recording));
        assert_eq!(tray_capture_mode("open"), None);
        assert_eq!(tray_capture_mode("exit"), None);
    }
}
