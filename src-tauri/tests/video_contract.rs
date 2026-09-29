//! Contrato da gravação de vídeo.
//!
//! Cobre o que não depende de placa de vídeo nem de dispositivo de áudio: o
//! ajuste da região, a tradução do fim da gravação, a compatibilidade do quarto
//! atalho, a reserva do arquivo, a escada de validação parametrizada por tipo de
//! mídia e a mixagem das duas fontes de áudio. O caminho nativo tem seu próprio
//! probe manual em `native_video_probe.rs`.

use std::{fs, sync::atomic::{AtomicU8, Ordering}};

use aioson_capture_lib::{
    assets::{
        HotkeySettings, MediaKind, atomic_file, hotkey_settings_directory, load_hotkey_settings,
        validate_exact_png, validate_exact_video,
    },
    capture::geometry::{MIN_SELECTION_EDGE, PhysicalRect},
    shell::{RECORDING_CANCEL, RECORDING_RUNNING, RECORDING_STOP,
        VIDEO_PAUSED, VIDEO_PAUSE_REQUESTED, VIDEO_RESUME_REQUESTED, signal_video_control},
    video::{
        AudioControl, AudioSource, VideoFinishReason, VideoPhase, VideoStatus,
        audio::{MAX_BUFFERED_FRAMES, SourceBuffer, mix, unavailable_message},
        classify_finish,
        cursor::{CursorShape, CursorShapeKind, CursorState, composite_cursor},
        encoder::{
            VIDEO_FRAMES_PER_SECOND, audio_frames_until, frame_duration, slot_timestamp,
            target_bitrate, timeline_slot,
        },
        frame::{BgraFrame, bgra_to_nv12, even_region},
        reserve_video_file,
    },
};

/// AC-video-recording-20/22: comandos duplicados não atravessam a transição,
/// e Parar/Cancelar encerram a partir de qualquer lado da pausa.
#[test]
fn video_pause_transitions_have_one_winner_and_terminal_commands_work_while_paused() {
    let control = AtomicU8::new(RECORDING_RUNNING);
    signal_video_control(&control, VIDEO_PAUSE_REQUESTED).unwrap();
    assert!(signal_video_control(&control, VIDEO_PAUSE_REQUESTED).is_err());
    assert!(signal_video_control(&control, VIDEO_RESUME_REQUESTED).is_err());
    assert_eq!(VideoPhase::from_control(control.load(Ordering::SeqCst)), VideoPhase::Pausing);
    control.store(VIDEO_PAUSED, Ordering::SeqCst);
    signal_video_control(&control, VIDEO_RESUME_REQUESTED).unwrap();
    assert!(signal_video_control(&control, VIDEO_RESUME_REQUESTED).is_err());
    control.store(VIDEO_PAUSED, Ordering::SeqCst);
    signal_video_control(&control, RECORDING_STOP).unwrap();
    assert!(signal_video_control(&control, RECORDING_CANCEL).is_err());

    control.store(VIDEO_PAUSE_REQUESTED, Ordering::SeqCst);
    signal_video_control(&control, RECORDING_CANCEL).unwrap();
    assert_eq!(control.load(Ordering::SeqCst), RECORDING_CANCEL);
}

/// AC-video-recording-22/23: sem quadro não há ativo, após quadros a mesma
/// classificação conserva o parcial independentemente da fase anterior.
#[test]
fn stopping_or_losing_the_target_from_a_pause_preserves_only_real_frames() {
    assert_eq!(classify_finish(&VideoFinishReason::Stopped, 0).0, VideoStatus::Empty);
    assert_eq!(classify_finish(&VideoFinishReason::Stopped, 50).0, VideoStatus::Ready);
    assert_eq!(classify_finish(&VideoFinishReason::TargetLost("Monitor removido".into()), 50).0, VideoStatus::Partial);
}

/// Cabeçalho mínimo de um MP4: o tamanho da primeira box e depois `ftyp`.
fn minimal_mp4() -> Vec<u8> {
    let mut bytes = vec![0, 0, 0, 24];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0; 16]);
    bytes
}

fn png_bytes() -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend_from_slice(&[0; 32]);
    bytes
}

// ---------------------------------------------------------------------------
// AC-video-recording-17 — região de lado ímpar
// ---------------------------------------------------------------------------

#[test]
fn an_odd_region_records_without_a_black_bar_or_a_shifted_origin() {
    let selection = PhysicalRect {
        x: 401,
        y: 233,
        width: 801,
        height: 451,
    };
    let recorded = even_region(selection).unwrap();
    // A imagem sai exatamente da região escolhida: a origem não anda e o ajuste
    // tira no máximo um pixel de cada eixo, em vez de completar o bloco NV12 com
    // preto.
    assert_eq!((recorded.x, recorded.y), (selection.x, selection.y));
    assert_eq!((recorded.width, recorded.height), (800, 450));
    assert_eq!(recorded.width % 2, 0);
    assert_eq!(recorded.height % 2, 0);
}

#[test]
fn the_smallest_allowed_selection_still_records() {
    // `MIN_SELECTION_EDGE` é par, então nenhuma seleção válida some no ajuste.
    assert_eq!(MIN_SELECTION_EDGE % 2, 0);
    let smallest = PhysicalRect {
        x: 0,
        y: 0,
        width: MIN_SELECTION_EDGE,
        height: MIN_SELECTION_EDGE,
    };
    assert_eq!(even_region(smallest).unwrap(), smallest);
}

// ---------------------------------------------------------------------------
// AC-video-recording-13 / RULE-04 / RULE-05 — fim da gravação
// ---------------------------------------------------------------------------

#[test]
fn every_ending_but_cancel_hands_over_the_video_recorded_so_far() {
    for reason in [
        VideoFinishReason::TargetLost("O monitor selecionado foi desconectado.".to_string()),
        VideoFinishReason::DiskExhausted("O disco ficou sem espaço.".to_string()),
        VideoFinishReason::Interrupted("O encoder recusou um trecho.".to_string()),
    ] {
        let (status, failure) = classify_finish(&reason, 300);
        assert_eq!(
            status,
            VideoStatus::Partial,
            "o vídeo até o ponto gravado precisa continuar disponível"
        );
        let failure = failure.expect("o motivo precisa chegar à tela");
        assert!(!failure.message.trim().is_empty());
        assert!(failure.recoverable);
    }
}

#[test]
fn stopping_normally_produces_a_ready_video_with_nothing_to_explain() {
    let (status, failure) = classify_finish(&VideoFinishReason::Stopped, 1_800);
    assert_eq!(status, VideoStatus::Ready);
    assert!(failure.is_none());
}

#[test]
fn cancelling_never_yields_a_video_to_keep() {
    let (status, failure) = classify_finish(&VideoFinishReason::Cancelled, 300);
    assert_eq!(status, VideoStatus::Empty);
    assert_eq!(failure.unwrap().code, "cancelled");
}

#[test]
fn a_recording_without_a_single_frame_reports_the_reason_instead_of_an_empty_file() {
    let (status, failure) = classify_finish(
        &VideoFinishReason::TargetLost("A região sumiu antes do primeiro frame.".to_string()),
        0,
    );
    assert_eq!(status, VideoStatus::Empty);
    assert_eq!(failure.unwrap().code, "target_lost");
}

// ---------------------------------------------------------------------------
// AC-video-recording-07 — qualidade legível dentro de um tamanho pequeno
// ---------------------------------------------------------------------------

#[test]
fn a_minute_of_a_typical_work_screen_stays_far_below_the_ten_megabyte_ceiling() {
    let bitrate = target_bitrate(1_280, 720, VIDEO_FRAMES_PER_SECOND);
    let megabytes_per_minute = f64::from(bitrate) * 60.0 / 8.0 / (1024.0 * 1024.0);
    assert!(
        megabytes_per_minute < 10.0,
        "a média pedida ao encoder já estoura o teto: {megabytes_per_minute:.2} MB/min"
    );
    // Piso: uma região pequena não pode cair a ponto de borrar texto.
    assert!(target_bitrate(320, 240, VIDEO_FRAMES_PER_SECOND) >= 600_000);
}

// ---------------------------------------------------------------------------
// AC-video-recording-02 / AC-video-recording-15 — a linha do tempo é o relógio
// ---------------------------------------------------------------------------

#[test]
fn consecutive_frames_tile_the_timeline_without_a_gap_in_the_middle() {
    // Slots 0, 1 e 2 entregues em sequência: as durações se encaixam exatamente,
    // sem sobreposição nem buraco.
    let first = slot_timestamp(0, VIDEO_FRAMES_PER_SECOND);
    let second = slot_timestamp(1, VIDEO_FRAMES_PER_SECOND);
    let third = slot_timestamp(2, VIDEO_FRAMES_PER_SECOND);
    assert_eq!(first + frame_duration(first, second), second);
    assert_eq!(second + frame_duration(second, third), third);
}

#[test]
fn a_dropped_slot_stretches_the_previous_frame_instead_of_shortening_the_video() {
    // Encoder atrasado: os slots 1 e 2 são descartados e o quadro do slot 0 dura
    // até o slot 3. O vídeo perde suavidade e não perde tempo.
    let start = slot_timestamp(0, VIDEO_FRAMES_PER_SECOND);
    let resumed = slot_timestamp(3, VIDEO_FRAMES_PER_SECOND);
    assert_eq!(start + frame_duration(start, resumed), resumed);
    // Três slots de cadência, exatos na grade: 3/20 s = 1 500 000 unidades de
    // 100 ns. A grade trunca, então quadros vizinhos podem diferir de uma
    // unidade entre si — o que não pode variar é onde cada slot cai.
    assert_eq!(frame_duration(start, resumed), 1_500_000);
}

#[test]
fn ten_minutes_of_recording_stay_within_a_second_of_the_wall_clock() {
    let ten_minutes_100ns = 10_000_000_i64 * 600;
    let slot = timeline_slot(ten_minutes_100ns, VIDEO_FRAMES_PER_SECOND);
    let timestamp = slot_timestamp(slot, VIDEO_FRAMES_PER_SECOND);
    let drift = (ten_minutes_100ns - timestamp).abs();
    assert!(
        drift < 10_000_000,
        "a grade de apresentação já desviou {drift} unidades de 100 ns em dez minutos"
    );
    // A contagem de slots nunca acelera: dez minutos a 20 fps são 12 000 slots.
    assert_eq!(slot, 12_000);
}

#[test]
fn a_machine_under_load_never_produces_a_faster_video_than_the_clock() {
    // Metade dos slots perdidos: o último instante entregue continua sendo o
    // instante real, não metade dele.
    let emitted: Vec<i64> = (0..600)
        .filter(|slot| slot % 2 == 0)
        .map(|slot| slot_timestamp(slot, VIDEO_FRAMES_PER_SECOND))
        .collect();
    let total: i64 = emitted
        .windows(2)
        .map(|pair| frame_duration(pair[0], pair[1]))
        .sum();
    let last = *emitted.last().unwrap();
    assert_eq!(total, last, "a soma das durações precisa fechar no relógio");
    // 300 quadros entregues, mas o arquivo dura os ~29,9 s do slot 598 — e não
    // os ~15 s que um contador de quadros produziria. É a diferença entre um
    // vídeo com menos suavidade e um vídeo acelerado.
    assert_eq!(last, slot_timestamp(598, VIDEO_FRAMES_PER_SECOND));
    assert!(
        (last - 299_000_000).abs() <= 1,
        "o instante final encolheu porque quadros foram descartados: {last}"
    );
    assert_eq!(emitted.len(), 300);
}

// ---------------------------------------------------------------------------
// AC-video-recording-03 / RULE-video-recording-01 — sem teto de duração
// ---------------------------------------------------------------------------

#[test]
fn no_duration_ceiling_is_coded_into_the_recording_path() {
    // A sequência tem teto e o declara em constantes; o vídeo não pode ter
    // nenhum equivalente escondido no caminho de gravação.
    for source in [
        include_str!("../src/video/session.rs"),
        include_str!("../src/video/mod.rs"),
        include_str!("../src/video/encoder.rs"),
    ] {
        let lowered = source.to_ascii_lowercase();
        for forbidden in [
            "max_video_duration",
            "max_recording_duration",
            "max_video_frames",
            "limitreached",
        ] {
            assert!(
                !lowered.contains(forbidden),
                "o caminho de vídeo declara um teto de duração: {forbidden}"
            );
        }
    }
    // E o fim da gravação não tem um motivo "limite atingido" para reportar.
    for reason in [
        VideoFinishReason::Stopped,
        VideoFinishReason::Cancelled,
        VideoFinishReason::TargetLost(String::new()),
        VideoFinishReason::DiskExhausted(String::new()),
        VideoFinishReason::Interrupted(String::new()),
    ] {
        let (_, failure) = classify_finish(&reason, 10);
        assert_ne!(
            failure.map(|value| value.code).unwrap_or_default(),
            "limit_reached"
        );
    }
}

// ---------------------------------------------------------------------------
// AC-video-recording-06 / RULE-video-recording-02 — um único formato de saída
// ---------------------------------------------------------------------------

#[test]
fn the_only_output_is_a_fragmented_mp4_with_h264() {
    let source = include_str!("../src/video/encoder.rs");
    // Contêiner fragmentado declarado por atributo — não pela extensão do
    // arquivo, que produziria um MP4 comum e mataria AC-video-recording-16.
    assert!(source.contains("MFTranscodeContainerType_FMPEG4"));
    assert!(source.contains("MF_TRANSCODE_CONTAINERTYPE"));
    assert!(
        source.contains("MFCreateSinkWriterFromURL(PCWSTR::null()"),
        "o sink nunca pode ser escolhido pela extensão do arquivo"
    );
    assert!(source.contains("MFVideoFormat_H264"));

    // RULE-video-recording-02: nenhum segundo formato é produzido ou oferecido.
    let lowered = source.to_ascii_lowercase();
    for forbidden in ["webm", "mfvideoformat_vp8", "mfvideoformat_vp9", "gif"] {
        assert!(
            !lowered.contains(forbidden),
            "o encoder oferece um segundo formato: {forbidden}"
        );
    }
    assert_eq!(MediaKind::Mp4.extension(), "mp4");
}

// ---------------------------------------------------------------------------
// A grade de amostras do áudio é função do relógio
// ---------------------------------------------------------------------------

/// Sustenta AC-video-recording-04, mas não o prova sozinho: aqui só se verifica
/// que o número de amostras é derivado do relógio, não acumulado por tique. A
/// prova de que as duas fontes reais chegam ao arquivo está logo abaixo.
#[test]
fn the_sample_grid_is_derived_from_the_clock_instead_of_accumulated() {
    let ten_minutes_100ns = 10_000_000_i64 * 600;
    // 48 kHz por 600 s: qualquer desvio aqui vira defasagem audível no fim.
    assert_eq!(audio_frames_until(ten_minutes_100ns), 28_800_000);
    // Um ponto arbitrário no meio continua sendo função do relógio, não de uma
    // soma acumulada por tique.
    assert_eq!(audio_frames_until(ten_minutes_100ns / 2), 14_400_000);
}

// ---------------------------------------------------------------------------
// AC-video-recording-04 / RULE-video-recording-09 — sistema e microfone em uma
// faixa única mixada
// ---------------------------------------------------------------------------

/// O arquivo declara **uma** faixa de áudio, e as duas fontes são somadas nela.
/// Duas faixas fariam metade do áudio sumir no celular, que é o destino
/// declarado (WhatsApp, Telegram).
#[test]
fn the_two_sources_are_summed_into_a_single_track_instead_of_two() {
    let encoder = include_str!("../src/video/encoder.rs");
    // Exatamente um stream de áudio é criado no sink writer.
    assert_eq!(
        encoder.matches("add_audio_stream").count(),
        2,
        "o encoder precisa declarar um único stream de áudio (definição + chamada)"
    );

    // E o mixer soma as duas fontes amostra a amostra, sem escolher uma delas.
    let system = vec![1_000_i16, 1_000, 1_000, 1_000];
    let microphone = vec![500_i16, 500, 500, 500];
    assert_eq!(mix(&system, &microphone), vec![1_500_i16; 4]);
    // Cada fonte sozinha chega ao arquivo no seu próprio nível: somar sem
    // atenuar é o que impede a narração de ficar baixa por existir som na tela.
    assert_eq!(mix(&system, &[0, 0, 0, 0]), system);
    assert_eq!(mix(&[0, 0, 0, 0], &microphone), microphone);
}

/// Dez minutos depois, som e imagem continuam alinhados porque o mixer produz
/// exatamente os quadros que o relógio pediu — inclusive quando a fonte entregou
/// menos (loopback mudo) ou nada (dispositivo sumiu).
#[test]
fn a_source_that_delivers_less_than_the_clock_asked_never_shifts_the_track() {
    let mut buffer = SourceBuffer::default();
    // Meio segundo pedido, um décimo entregue.
    buffer.push(&vec![1_234_i16; 4_800 * 2]);
    let taken = buffer.take(24_000, false);
    assert_eq!(
        taken.len(),
        24_000 * 2,
        "faltar amostra não pode encurtar a faixa; encurtar é o que gera defasagem"
    );
    assert!(taken[..9_600].iter().all(|sample| *sample == 1_234));
    assert!(taken[9_600..].iter().all(|sample| *sample == 0));
}

// ---------------------------------------------------------------------------
// AC-video-recording-05 / RULE-video-recording-03 — mudo por fonte e fonte
// ausente
// ---------------------------------------------------------------------------

/// BR-video-recording-04: silenciar tira só aquela fonte do arquivo, a partir
/// daquele ponto. A outra continua, e a gravação não é interrompida.
#[test]
fn muting_one_source_removes_only_that_source_from_the_file() {
    let control = AudioControl::default();
    control.publish_availability(AudioSource::System, true, None);
    control.publish_availability(AudioSource::Microphone, true, None);

    control.set_muted(AudioSource::Microphone, true);

    assert!(control.is_muted(AudioSource::Microphone));
    assert!(!control.is_muted(AudioSource::System));
    // O catálogo registra só o que de fato entrou no arquivo.
    assert_eq!(control.recorded_labels(), vec!["Sistema".to_string()]);

    let mut microphone = SourceBuffer::default();
    microphone.push(&vec![9_000_i16; 8]);
    let muted = microphone.take(4, true);
    assert!(
        muted.iter().all(|sample| *sample == 0),
        "a fonte silenciada entra como silêncio, não como áudio atenuado"
    );
}

/// RULE-video-recording-03: fonte ausente ou negada nunca impede a gravação —
/// ela é registrada como indisponível e o vídeo sai com o que existia.
#[test]
fn an_absent_source_is_reported_without_stopping_the_recording() {
    let control = AudioControl::default();
    control.publish_availability(AudioSource::System, true, None);
    control.publish_availability(
        AudioSource::Microphone,
        false,
        Some(unavailable_message(AudioSource::Microphone, true)),
    );

    let states = control.snapshot();
    let microphone = states
        .iter()
        .find(|state| state.source == AudioSource::Microphone)
        .expect("a fonte indisponível continua visível no HUD");
    assert!(!microphone.available);
    assert!(
        microphone
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("Privacidade")),
        "o microfone bloqueado pela política do Windows diz o que fazer a respeito"
    );
    // A outra fonte segue viva: a gravação não é interrompida por isto.
    assert_eq!(control.recorded_labels(), vec!["Sistema".to_string()]);
}

/// Uma fonte que some no meio não pode crescer sem limite enquanto ninguém a
/// consome, nem represar áudio velho para tocar depois.
#[test]
fn a_stalled_source_stays_bounded_instead_of_growing_with_the_recording() {
    let mut buffer = SourceBuffer::default();
    buffer.push(&vec![1_i16; MAX_BUFFERED_FRAMES * 2 * 3]);
    assert_eq!(buffer.len_frames(), MAX_BUFFERED_FRAMES);
}

// ---------------------------------------------------------------------------
// AC-video-recording-14 — o ponteiro entra no vídeo
// ---------------------------------------------------------------------------

#[test]
fn the_pointer_reaches_the_encoded_frame_at_the_reported_position() {
    let mut frame = BgraFrame {
        pixels: [0_u8, 0, 0, 255].repeat(8 * 8),
        width: 8,
        height: 8,
    };
    let shape = CursorShape::new(
        CursorShapeKind::Color,
        2,
        2,
        8,
        vec![255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
    )
    .unwrap();
    // Região começando em (100, 50) do desktop, ponteiro em (104, 52).
    composite_cursor(
        &mut frame,
        100,
        50,
        &CursorState {
            shape: Some(shape),
            x: 104,
            y: 52,
            visible: true,
        },
    );
    let mut nv12 = Vec::new();
    bgra_to_nv12(&frame, &mut nv12).unwrap();
    // O bloco branco do ponteiro chega ao plano de luminância na posição certa.
    assert_eq!(nv12[2 * 8 + 4], 235);
    assert_eq!(nv12[2 * 8 + 5], 235);
    // E o resto do quadro continua preto.
    assert_eq!(nv12[0], 16);
}

// ---------------------------------------------------------------------------
// Compatibilidade do quarto atalho
// ---------------------------------------------------------------------------

#[test]
fn a_settings_snapshot_written_before_video_keeps_its_three_hotkeys() {
    let root = tempfile::tempdir().unwrap();
    let directory = hotkey_settings_directory(root.path());
    fs::create_dir_all(&directory).unwrap();
    // Formato de três campos, exatamente como o app gravava antes desta feature.
    fs::write(
        directory.join("hotkeys-000000000000000000000000000000000000000-old.json"),
        br#"{"launcher":"Ctrl+Alt+1","screenshot":"Ctrl+Alt+2","recording":"Ctrl+Alt+3"}"#,
    )
    .unwrap();

    let loaded = load_hotkey_settings(&directory).expect("o snapshot antigo continua válido");
    assert_eq!(loaded.launcher, "Ctrl+Alt+1");
    assert_eq!(loaded.screenshot, "Ctrl+Alt+2");
    assert_eq!(loaded.recording, "Ctrl+Alt+3");
    // O quarto campo entra pelo default em vez de derrubar o arquivo inteiro em
    // `hotkey_settings_corrupt`.
    assert_eq!(loaded.video, HotkeySettings::default().video);
}

#[test]
fn the_four_hotkeys_must_differ_from_one_another() {
    let mut settings = HotkeySettings::default();
    settings.validate_text().expect("os defaults não colidem");

    settings.video = settings.recording.clone();
    let error = settings.validate_text().unwrap_err();
    assert_eq!(error.code, "hotkey_conflict");

    settings.video = settings.launcher.to_ascii_uppercase();
    assert_eq!(settings.validate_text().unwrap_err().code, "hotkey_conflict");
}

// ---------------------------------------------------------------------------
// AC-video-recording-16 — o arquivo é o recurso desde o primeiro byte
// ---------------------------------------------------------------------------

#[test]
fn the_video_file_is_reserved_under_its_final_name_before_the_first_byte() {
    let root = tempfile::tempdir().unwrap();
    let (id, path, created_at_ms) = reserve_video_file(root.path()).unwrap();

    assert!(path.is_absolute());
    assert!(!path.exists(), "reservar não cria arquivo");
    assert!(created_at_ms > 0);
    let name = path.file_name().unwrap().to_str().unwrap();
    // Mesmo formato de nome dos PNGs: é o que faz o vídeo passar pela validação
    // de captura gerenciada sem um segundo caminho.
    assert!(name.starts_with("capture-"));
    assert!(name.ends_with(".mp4"));
    assert!(name.contains(&id));

    // Um segundo pedido nunca devolve o mesmo caminho.
    let (_, other, _) = reserve_video_file(root.path()).unwrap();
    assert_ne!(path, other);
}

#[test]
fn reserving_a_name_that_already_exists_is_refused_instead_of_overwriting() {
    let root = tempfile::tempdir().unwrap();
    atomic_file::write_new_file(root.path(), "capture-taken.mp4", b"ja existe").unwrap();
    let error = atomic_file::reserve_new_path(root.path(), "capture-taken.mp4").unwrap_err();
    assert_eq!(error.code, "file_unavailable");

    for invalid in ["", "sub/dir.mp4", r"sub\dir.mp4"] {
        assert!(atomic_file::reserve_new_path(root.path(), invalid).is_err());
    }
}

// ---------------------------------------------------------------------------
// Guard da duplicação exclusiva
// ---------------------------------------------------------------------------

/// `DuplicateOutput` é exclusiva por saída e por processo. Sem este guard a
/// tentativa de screenshot durante a gravação cairia no ramo que degrada em
/// silêncio para o GDI e devolveria um quadro preto — uma captura errada em vez
/// de uma mensagem — além de zerar o cache global de device no caminho.
#[test]
#[cfg(target_os = "windows")]
fn a_screenshot_during_a_video_recording_is_refused_instead_of_silently_black() {
    use aioson_capture_lib::capture::{
        self,
        windows_dxgi::{set_video_session_active, video_session_active},
    };

    assert!(!video_session_active(), "nenhuma gravação deveria estar ativa");
    set_video_session_active(true);
    let refused = capture::capture_frame(PhysicalRect {
        x: 0,
        y: 0,
        width: 64,
        height: 64,
    });
    set_video_session_active(false);

    let error = refused.expect_err("a captura precisa recusar durante a gravação");
    assert_eq!(error.code, "capture_busy");
    assert!(error.recoverable, "o operador resolve parando a gravação");
    assert!(
        error.message.contains("gravação"),
        "a mensagem precisa dizer por que a captura foi recusada: {}",
        error.message
    );
    assert!(!video_session_active(), "o guard precisa voltar a liberar");
}

/// O guard vive num `static`, então tem de valer para qualquer chamador do
/// backend — não só para quem consultá-lo antes.
#[test]
#[cfg(target_os = "windows")]
fn the_duplication_guard_is_declared_where_the_silent_gdi_fallback_lives() {
    let source = include_str!("../src/capture/windows_dxgi.rs");
    assert!(source.contains("VIDEO_SESSION_ACTIVE"));
    // A recusa é `NativeFailure::App`, que propaga; `Windows(_)` cairia no GDI.
    assert!(source.contains("NativeFailure::App(AppError::new(\n            \"capture_busy\","));
}

// ---------------------------------------------------------------------------
// Escada de validação por tipo de mídia
// ---------------------------------------------------------------------------

#[test]
fn a_video_is_validated_by_its_own_signature_and_extension() {
    let root = tempfile::tempdir().unwrap();
    let video = root.path().join("capture-video.mp4");
    fs::write(&video, minimal_mp4()).unwrap();
    let raw = video.to_string_lossy().to_string();
    assert!(validate_exact_video(&video, &raw).is_ok());

    // Um MP4 não passa pela porta do PNG, e vice-versa.
    assert!(validate_exact_png(&video, &raw).is_err());

    let png = root.path().join("capture-image.png");
    fs::write(&png, png_bytes()).unwrap();
    let png_raw = png.to_string_lossy().to_string();
    assert!(validate_exact_png(&png, &png_raw).is_ok());
    assert!(validate_exact_video(&png, &png_raw).is_err());
}

#[test]
fn a_file_that_only_pretends_to_be_a_video_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let fake = root.path().join("capture-fake.mp4");
    fs::write(&fake, b"nao sou um mp4 de verdade").unwrap();
    let raw = fake.to_string_lossy().to_string();
    let error = validate_exact_video(&fake, &raw).unwrap_err();
    assert_eq!(error.code, "file_unavailable");

    // Arquivo vazio também: um sink writer que morreu antes do cabeçalho não
    // pode passar por vídeo válido.
    let empty = root.path().join("capture-empty.mp4");
    fs::write(&empty, b"").unwrap();
    assert!(validate_exact_video(&empty, &empty.to_string_lossy()).is_err());
}

#[test]
fn the_two_media_kinds_declare_the_extensions_the_catalog_stores() {
    assert_eq!(MediaKind::Png.extension(), "png");
    assert_eq!(MediaKind::Mp4.extension(), "mp4");
}
