#![cfg(target_os = "windows")]

//! Probe manual do contêiner e do encoder de vídeo.
//!
//! Roda à mão (`--ignored`) porque depende do encoder H.264 instalado na
//! máquina e porque o veredito é humano: o plano manda **parar e voltar ao dono**
//! se o arquivo parcial não for aceito pelos destinos declarados. Ele produz dois
//! arquivos e imprime os caminhos:
//!
//! - `...-complete.mp4`: gravação encerrada normalmente.
//! - `...-truncated.mp4`: o sink writer é solto **sem** `Finalize`, que é o que
//!   sobra no disco quando o app é morto no meio da gravação
//!   (AC-video-recording-16 / RULE-video-recording-12).
//!
//! Confira os dois no player do Windows, no WhatsApp e no Telegram.

use std::{env, path::PathBuf, ptr};

use aioson_capture_lib::video::{
    VideoFinishReason,
    encoder::{HUNDRED_NANOS_PER_SECOND, MediaRuntime, VIDEO_FRAMES_PER_SECOND, VideoEncoder},
    frame::{BgraFrame, bgra_to_nv12},
};
use windows::{
    Win32::Media::MediaFoundation::{
        IMFActivate, MFMediaType_Video, MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_ALL,
        MFT_FRIENDLY_NAME_Attribute, MFT_REGISTER_TYPE_INFO, MFTEnumEx, MFVideoFormat_H264,
    },
    Win32::System::Com::CoTaskMemFree,
    core::PWSTR,
};

const PROBE_WIDTH: u32 = 1_280;
const PROBE_HEIGHT: u32 = 720;
const PROBE_SECONDS: u32 = 3;

fn probe_directory() -> PathBuf {
    env::var("AIOSON_VIDEO_PROBE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| env::temp_dir())
}

/// Lista os encoders H.264 registrados. Se vier vazio, nenhuma configuração de
/// sink writer resolve: a máquina não tem o encoder e BR-video-recording-01 é o
/// comportamento correto.
fn print_h264_encoders() {
    let output = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: MFVideoFormat_H264,
    };
    let mut activates: *mut Option<IMFActivate> = ptr::null_mut();
    let mut count = 0_u32;
    let enumerated = unsafe {
        MFTEnumEx(
            MFT_CATEGORY_VIDEO_ENCODER,
            MFT_ENUM_FLAG_ALL,
            None,
            Some(&output),
            &mut activates,
            &mut count,
        )
    };
    if enumerated.is_err() || activates.is_null() {
        println!("encoders H.264: enumeração falhou");
        return;
    }
    println!("encoders H.264 registrados: {count}");
    for index in 0..count as usize {
        // SAFETY: `MFTEnumEx` devolveu um array com `count` posições válidas.
        let activate = unsafe { (*activates.add(index)).clone() };
        let Some(activate) = activate else {
            continue;
        };
        let mut name = PWSTR::null();
        let mut length = 0_u32;
        let read = unsafe {
            activate.GetAllocatedString(&MFT_FRIENDLY_NAME_Attribute, &mut name, &mut length)
        };
        if read.is_ok() {
            let value = unsafe { name.to_string() }.unwrap_or_default();
            println!("  [{index}] {value}");
            unsafe { CoTaskMemFree(Some(name.as_ptr().cast())) };
        } else {
            println!("  [{index}] (sem nome)");
        }
    }
    unsafe { CoTaskMemFree(Some(activates.cast())) };
}

/// Quadro sintético com barras finas de alto contraste — o pior caso para o
/// encoder e o mais parecido com texto de terminal — e um bloco que anda, para
/// que o movimento seja visível na reprodução.
fn synthetic_frame(index: u32) -> BgraFrame {
    let mut frame = BgraFrame::new(PROBE_WIDTH, PROBE_HEIGHT).unwrap();
    let width = PROBE_WIDTH as usize;
    for y in 0..PROBE_HEIGHT as usize {
        for x in 0..width {
            let pixel = (y * width + x) * 4;
            let bar = if x % 6 < 2 { 235 } else { 16 };
            frame.pixels[pixel] = bar;
            frame.pixels[pixel + 1] = bar;
            frame.pixels[pixel + 2] = bar;
            frame.pixels[pixel + 3] = 255;
        }
    }
    let block_x = (index as usize * 12) % (width - 160);
    for y in 80..240 {
        for x in block_x..block_x + 160 {
            let pixel = (y * width + x) * 4;
            frame.pixels[pixel] = 40;
            frame.pixels[pixel + 1] = 200;
            frame.pixels[pixel + 2] = 255;
            frame.pixels[pixel + 3] = 255;
        }
    }
    frame
}

fn write_probe_file(path: &PathBuf, finalize: bool) -> u64 {
    let _ = std::fs::remove_file(path);
    let encoder = VideoEncoder::create(path, PROBE_WIDTH, PROBE_HEIGHT, VIDEO_FRAMES_PER_SECOND)
        .expect("o Windows deve oferecer um encoder H.264 para a gravação de vídeo");
    let frames = PROBE_SECONDS * VIDEO_FRAMES_PER_SECOND;
    let interval = HUNDRED_NANOS_PER_SECOND / i64::from(VIDEO_FRAMES_PER_SECOND);
    let mut nv12 = Vec::new();
    let mut audio_frames_written = 0_u64;
    for index in 0..frames {
        bgra_to_nv12(&synthetic_frame(index), &mut nv12).unwrap();
        let timestamp = i64::from(index) * interval;
        encoder
            .write_video(&nv12, timestamp, interval)
            .expect("o encoder deve aceitar um frame NV12");
        // A faixa de áudio existe desde o primeiro byte, como no produto.
        let target = aioson_capture_lib::video::encoder::audio_frames_until(timestamp + interval);
        if target > audio_frames_written {
            let count = target - audio_frames_written;
            let silence =
                vec![0_u8; aioson_capture_lib::video::encoder::pcm_len_for_frames(count)];
            let start = (audio_frames_written * 10_000_000 / 48_000) as i64;
            let span = (count * 10_000_000 / 48_000) as i64;
            encoder
                .write_audio(&silence, start, span)
                .expect("o encoder deve aceitar silêncio PCM");
            audio_frames_written = target;
        }
    }
    if finalize {
        encoder.finalize().expect("o arquivo deve fechar");
    } else {
        // Solta o sink writer sem `Finalize`: é o que o disco vê quando o
        // processo é morto no meio da gravação.
        drop(encoder);
    }
    std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0)
}

fn coordinate(name: &str, default: i32) -> i32 {
    env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn extent(name: &str, default: u32) -> u32 {
    env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

/// Grava a tela de verdade pelo mesmo caminho que o app usa.
///
/// Cobre o que o probe de contêiner não alcança: duplicação persistente, recorte
/// da região, composição do ponteiro, conversão NV12 e a linha do tempo guiada
/// pelo relógio. Fica `#[ignore]` porque exige um desktop interativo.
#[test]
#[ignore = "requires an interactive Windows desktop; records the real screen for a few seconds"]
fn native_video_probe_records_the_real_desktop_through_the_session() {
    use std::sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
        mpsc,
    };
    use std::time::{Duration, Instant};

    use aioson_capture_lib::{
        capture::geometry::PhysicalRect,
        shell::{RECORDING_RUNNING, RECORDING_STOP, VIDEO_PAUSED, VIDEO_PAUSE_REQUESTED,
            VIDEO_RESUME_REQUESTED, signal_video_control},
        video::{AudioControl, session},
    };

    let seconds = u64::from(extent("AIOSON_PROBE_SECONDS", 5));
    // AC-video-recording-21/22: AIOSON_PROBE_PAUSE_SECONDS=10 exercita a emenda
    // pelo mesmo worker nativo; o tempo pausado não entra na duração esperada.
    let pause_seconds = u64::from(extent("AIOSON_PROBE_PAUSE_SECONDS", 0));
    let first_segment_seconds = u64::from(extent(
        "AIOSON_PROBE_FIRST_SEGMENT_SECONDS",
        (seconds / 2) as u32,
    )).min(seconds);
    let region = PhysicalRect {
        x: coordinate("AIOSON_PROBE_X", 200),
        y: coordinate("AIOSON_PROBE_Y", 160),
        width: extent("AIOSON_PROBE_WIDTH", 960),
        height: extent("AIOSON_PROBE_HEIGHT", 540),
    };
    let directory = probe_directory();
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("aioson-video-probe-desktop.mp4");
    let _ = std::fs::remove_file(&path);

    let control = Arc::new(AtomicU8::new(RECORDING_RUNNING));
    let (ready_sender, ready) = mpsc::sync_channel(1);
    let audio = Arc::new(AudioControl::default());
    let probe_audio = Arc::clone(&audio);
    let session_path = path.clone();
    let worker_control = Arc::clone(&control);
    let session_thread = std::thread::spawn(move || {
        session::run(region, &session_path, &worker_control, &audio, &ready_sender, &|tick| {
            let sources = probe_audio
                .snapshot()
                .into_iter()
                .map(|state| {
                    format!(
                        "{}: {}",
                        state.source.label(),
                        if !state.available {
                            "indisponível"
                        } else if state.muted {
                            "mudo"
                        } else {
                            "ativo"
                        }
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
            println!(
                "  {:>6} ms · {:>9} bytes · disco em risco: {} · {sources}",
                tick.elapsed_ms, tick.bytes_written, tick.disk_warning
            );
        })
    });
    let preparation = ready
        .recv_timeout(Duration::from_secs(30))
        .expect("a preparação precisa responder");
    preparation.expect("duplicação e encoder precisam estar disponíveis");
    // A sessão começa depois do ready: contar a preparação no intervalo de
    // gravação encurtaria o arquivo quando o Media Foundation inicializa frio.
    let started = Instant::now();
    if pause_seconds > 0 {
        let before = first_segment_seconds;
        std::thread::sleep(Duration::from_secs(before));
        signal_video_control(&control, VIDEO_PAUSE_REQUESTED).unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while control.load(Ordering::SeqCst) != VIDEO_PAUSED && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(control.load(Ordering::SeqCst), VIDEO_PAUSED, "o encoder precisa confirmar a pausa");
        let paused_bytes = std::fs::metadata(&path).unwrap().len();
        std::thread::sleep(Duration::from_secs(pause_seconds));
        // AC-video-recording-21: o arquivo não cresce nos dez segundos omitidos.
        assert_eq!(std::fs::metadata(&path).unwrap().len(), paused_bytes, "nenhum fragmento entra no arquivo durante a pausa");
        signal_video_control(&control, VIDEO_RESUME_REQUESTED).unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while control.load(Ordering::SeqCst) != RECORDING_RUNNING && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(control.load(Ordering::SeqCst), RECORDING_RUNNING, "a captura precisa retomar");
        std::thread::sleep(Duration::from_secs(seconds - before));
    } else {
        std::thread::sleep(Duration::from_secs(seconds));
    }
    signal_video_control(&control, RECORDING_STOP).unwrap();
    let report = session_thread
        .join()
        .expect("a thread da sessão precisa terminar")
        .expect("a sessão precisa ter iniciado");
    let wall_clock = started.elapsed();

    let bytes = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    println!("gravado:   {} ({bytes} bytes)", path.display());
    println!(
        "duração:   {} ms (relógio: {} ms) · {} quadros · fim: {:?}",
        report.duration_ms,
        wall_clock.as_millis(),
        report.frame_count,
        report.reason
    );

    assert_eq!(report.reason, VideoFinishReason::Stopped);
    assert!(bytes > 0, "a gravação precisa deixar arquivo no disco");
    assert!(
        report.frame_count > seconds * 5,
        "cadência baixa demais: {} quadros em {seconds} s",
        report.frame_count
    );
    // AC-video-recording-15 e AC-video-recording-21: a duração acompanha apenas
    // os segundos ativos, mesmo quando o relógio de parede inclui a pausa.
    let drift = report.duration_ms.abs_diff(seconds * 1_000);
    assert!(
        drift < 1_000,
        "a duração desviou {drift} ms do relógio em {seconds} s"
    );
    println!("\nAbra o arquivo e confira o ponteiro do mouse dentro da região.");
}

#[test]
#[ignore = "requires a Windows desktop with an H.264 encoder; the verdict is manual playback"]
fn native_video_probe_writes_a_fragmented_mp4_that_survives_truncation() {
    let _runtime = MediaRuntime::enter().expect("Media Foundation deve iniciar");
    print_h264_encoders();

    let directory = probe_directory();
    std::fs::create_dir_all(&directory).unwrap();
    let complete = directory.join("aioson-video-probe-complete.mp4");
    let truncated = directory.join("aioson-video-probe-truncated.mp4");

    let complete_bytes = write_probe_file(&complete, true);
    let truncated_bytes = write_probe_file(&truncated, false);

    println!("completo:  {} ({complete_bytes} bytes)", complete.display());
    println!("truncado:  {} ({truncated_bytes} bytes)", truncated.display());
    let seconds = f64::from(PROBE_SECONDS);
    println!(
        "taxa efetiva: {:.0} kbps ({:.2} MB por minuto)",
        (complete_bytes as f64 * 8.0 / seconds) / 1_000.0,
        (complete_bytes as f64 / seconds) * 60.0 / (1024.0 * 1024.0)
    );

    assert!(
        complete_bytes > 0,
        "a gravação encerrada normalmente precisa deixar arquivo"
    );
    // O ponto do contêiner fragmentado: o cabeçalho e os fragmentos já estão no
    // disco antes de qualquer `Finalize`.
    assert!(
        truncated_bytes > 0,
        "o arquivo interrompido precisa continuar no disco com conteúdo"
    );
    println!(
        "\nConfira os dois arquivos no player do Windows, no WhatsApp e no Telegram.\n\
         Se o truncado não reproduzir nos destinos, PARE: a escolha do contêiner volta ao dono."
    );
}

/// Probe manual das fontes de áudio (AC-video-recording-04).
///
/// Abre loopback e microfone reais, deixa o mixer produzir dois segundos guiados
/// pela linha do tempo e relata o pico de cada janela. Silêncio absoluto em
/// **ambas** as fontes significaria que nada chegou ao arquivo — com o
/// microfone ligado, o ruído ambiente já basta para provar o contrário.
///
/// Toque algum som na máquina antes de rodar para ver o loopback subir também.
#[test]
#[ignore = "requires a Windows desktop with real audio endpoints"]
fn native_video_probe_captures_real_audio_from_both_sources() {
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    use aioson_capture_lib::video::{
        AudioControl, AudioSource,
        audio::AudioCapture,
        encoder::{AUDIO_SAMPLE_RATE, MediaRuntime},
    };

    let _runtime = MediaRuntime::enter().expect("Media Foundation deve iniciar");
    let control = Arc::new(AudioControl::default());
    let mut capture = AudioCapture::start(&control);

    for state in control.snapshot() {
        println!(
            "{}: {}",
            state.source.label(),
            if state.available {
                "disponível".to_string()
            } else {
                state.detail.clone().unwrap_or_else(|| "indisponível".to_string())
            }
        );
    }

    // Janelas de 100 ms, como o encoder pede a cada punhado de quadros.
    let window_frames = (AUDIO_SAMPLE_RATE / 10) as usize;
    let mut overall_peak = 0_i16;
    for step in 0..20 {
        thread::sleep(Duration::from_millis(100));
        let pcm = capture.take_pcm(window_frames, &control);
        assert_eq!(
            pcm.len(),
            window_frames * 2 * 2,
            "o mixer precisa entregar exatamente o que a linha do tempo pediu"
        );
        let peak = pcm
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]).saturating_abs())
            .max()
            .unwrap_or(0);
        overall_peak = overall_peak.max(peak);
        if step % 5 == 0 {
            println!("  janela {step:>2} · pico {peak}");
        }
    }

    // Metade do teste: silenciar não pode interromper nada, e o que sai vira
    // silêncio de imediato (BR-video-recording-04).
    control.set_muted(AudioSource::System, true);
    control.set_muted(AudioSource::Microphone, true);
    thread::sleep(Duration::from_millis(200));
    let muted = capture.take_pcm(window_frames, &control);
    let muted_peak = muted
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]).saturating_abs())
        .max()
        .unwrap_or(0);

    println!("pico máximo com as fontes ativas: {overall_peak}");
    println!("pico com as duas fontes mudas:    {muted_peak}");
    assert_eq!(muted_peak, 0, "silenciar precisa zerar o que entra no arquivo");

    let any_available = control.snapshot().iter().any(|state| state.available);
    if any_available {
        assert!(
            overall_peak > 0,
            "com uma fonte disponível o mixer não pode entregar só silêncio"
        );
    } else {
        println!("nenhuma fonte disponível nesta máquina; a gravação seguiria muda por contrato");
    }
}
