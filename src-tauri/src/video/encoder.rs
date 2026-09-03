//! Escrita do `.mp4` H.264 pelo Media Foundation.
//!
//! O contêiner é MPEG-4 **fragmentado**, declarado por atributo sobre um byte
//! stream: deixar a extensão do arquivo escolher o sink produziria um MP4 comum,
//! cujo índice só é escrito no `Finalize` — e aí uma queda do app durante a
//! gravação deixaria um arquivo que nenhum player abre (RULE-video-recording-12).
//! No fragmentado o cabeçalho vai na frente e cada fragmento fecha sozinho, então
//! o arquivo parcial **é** o recurso.
//!
//! As duas faixas são criadas antes do primeiro `WriteSample` porque os índices
//! de stream congelam ao começar a escrita. Sem fonte de áudio a faixa recebe
//! silêncio: acrescentá-la depois exigiria reescrever o arquivo.

use std::path::Path;

use crate::{AppError, AppResult};

/// Cadência alvo. Trinta quadros por segundo é o que faz uma transição de UI
/// parecer transição em vez de sequência de fotos.
pub const VIDEO_FRAMES_PER_SECOND: u32 = 30;
/// Um fragmento por keyframe: a cada dois segundos o arquivo em disco ganha mais
/// um trecho reproduzível por conta própria.
pub const VIDEO_KEYFRAME_SECONDS: u32 = 2;
pub const AUDIO_SAMPLE_RATE: u32 = 48_000;
pub const AUDIO_CHANNELS: u32 = 2;
pub const AUDIO_BITS_PER_SAMPLE: u32 = 16;
/// 96 kbps: o suficiente para narração e som de sistema sem disputar espaço com
/// a legibilidade do texto, que é o que PROM-02 pede.
///
/// O AAC do Media Foundation só negocia 12 000, 16 000, 20 000 e 24 000 B/s a
/// 48 kHz. Este é o degrau mais baixo que existe; abaixo dele o stream de áudio
/// deixa de negociar e a gravação sai muda.
pub const AUDIO_BYTES_PER_SECOND: u32 = 12_000;

/// Unidade de tempo do Media Foundation.
pub const HUNDRED_NANOS_PER_SECOND: i64 = 10_000_000;

/// Bitrate alvo do vídeo.
///
/// AC-video-recording-07 quer duas coisas ao mesmo tempo: texto legível e um
/// minuto abaixo de 10 MB. O valor abaixo é a média pedida ao encoder, não um
/// piso — em tela de trabalho, que fica parada a maior parte do tempo, o arquivo
/// sai bem menor. O teto evita que uma região enorme peça mais banda do que os
/// mensageiros aceitam reproduzir.
/// Só governa o encoder que **recusa** o modo qualidade e cai no bitrate médio
/// (ver `ENCODER_QUALITY`); onde a qualidade constante é aceita, este valor é
/// advisory.
pub fn target_bitrate(width: u32, height: u32, frames_per_second: u32) -> u32 {
    let pixels = u64::from(width) * u64::from(height);
    let bits = pixels * u64::from(frames_per_second) / 40;
    u32::try_from(bits.clamp(600_000, 4_000_000)).unwrap_or(4_000_000)
}

/// Bytes de um bloco PCM entrelaçado com a duração pedida.
pub fn pcm_len_for_frames(sample_frames: u64) -> usize {
    usize::try_from(sample_frames * u64::from(AUDIO_CHANNELS) * u64::from(AUDIO_BITS_PER_SAMPLE / 8))
        .unwrap_or(0)
}

/// Em qual slot da cadência o instante decorrido cai.
///
/// O slot vem do relógio, nunca de um contador de quadros. É essa diferença que
/// faz uma gravação de dez minutos continuar com dez minutos quando a máquina
/// engasga: perdem-se slots, não segundos (RULE-video-recording-10).
pub fn timeline_slot(elapsed_100ns: i64, frames_per_second: u32) -> i64 {
    if elapsed_100ns <= 0 {
        return 0;
    }
    elapsed_100ns.saturating_mul(i64::from(frames_per_second)) / HUNDRED_NANOS_PER_SECOND
}

/// Instante de apresentação do slot, na grade regular da cadência.
pub fn slot_timestamp(slot: i64, frames_per_second: u32) -> i64 {
    slot.max(0).saturating_mul(HUNDRED_NANOS_PER_SECOND) / i64::from(frames_per_second)
}

/// Duração de um quadro: o espaço até o próximo instante entregue.
///
/// Quadros descartados sob carga não abrem buraco na linha do tempo — o quadro
/// anterior simplesmente dura mais. É o que garante que o arquivo não tenha
/// trecho faltando no meio (AC-video-recording-02) e que a soma das durações
/// termine no mesmo ponto do relógio (AC-video-recording-15).
pub fn frame_duration(timestamp_100ns: i64, next_timestamp_100ns: i64) -> i64 {
    (next_timestamp_100ns - timestamp_100ns).max(1)
}

/// Quantas amostras de áudio a linha do tempo já deveria ter produzido.
///
/// A gravação não tem teto de duração, então contar amostras acumuladas por
/// tique acumularia erro de arredondamento a cada segundo. Derivar do relógio
/// mantém áudio e imagem alinhados no minuto dez tanto quanto no primeiro
/// (AC-video-recording-04).
pub fn audio_frames_until(elapsed_100ns: i64) -> u64 {
    if elapsed_100ns <= 0 {
        return 0;
    }
    (elapsed_100ns as u64).saturating_mul(u64::from(AUDIO_SAMPLE_RATE))
        / (HUNDRED_NANOS_PER_SECOND as u64)
}

#[cfg(target_os = "windows")]
pub use platform::{MediaRuntime, VideoEncoder};

#[cfg(target_os = "windows")]
mod platform {
    use super::{
        AUDIO_BITS_PER_SAMPLE, AUDIO_BYTES_PER_SECOND, AUDIO_CHANNELS, AUDIO_SAMPLE_RATE,
        AppError, AppResult, Path, VIDEO_KEYFRAME_SECONDS, target_bitrate,
    };

    use windows::{
        Win32::Foundation::RPC_E_CHANGED_MODE,
        Win32::Media::MediaFoundation::{
            CODECAPI_AVEncCommonQuality, CODECAPI_AVEncCommonRateControlMode, IMFAttributes,
            IMFMediaType, IMFSinkWriter, MF_ACCESSMODE_WRITE, MF_FILEFLAGS_NONE,
            MF_MT_ALL_SAMPLES_INDEPENDENT, MF_MT_AUDIO_AVG_BYTES_PER_SECOND,
            MF_MT_AUDIO_BITS_PER_SAMPLE, MF_MT_AUDIO_BLOCK_ALIGNMENT, MF_MT_AUDIO_NUM_CHANNELS,
            MF_MT_AUDIO_SAMPLES_PER_SECOND, MF_MT_AVG_BITRATE, MF_MT_DEFAULT_STRIDE,
            MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE, MF_MT_MAJOR_TYPE,
            MF_MT_MAX_KEYFRAME_SPACING, MF_MT_MPEG2_PROFILE, MF_MT_PIXEL_ASPECT_RATIO,
            MF_MT_SUBTYPE, MF_OPENMODE_FAIL_IF_EXIST, MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS,
            MF_TRANSCODE_CONTAINERTYPE, MFAudioFormat_AAC, MFAudioFormat_PCM, MFCreateAttributes,
            MFCreateFile, MFCreateMediaType, MFCreateMemoryBuffer, MFCreateSample,
            MFCreateSinkWriterFromURL, MFMediaType_Audio, MFMediaType_Video,
            MFTranscodeContainerType_FMPEG4, MFVideoFormat_H264, MFVideoFormat_NV12,
            MFVideoInterlace_Progressive, MF_VERSION, MFSTARTUP_FULL, MFShutdown, MFStartup,
            eAVEncCommonRateControlMode_Quality, eAVEncH264VProfile_High,
        },
        Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize},
        core::{HSTRING, PCWSTR},
    };

    /// Qualidade constante em vez de bitrate constante: numa tela parada o
    /// arquivo encolhe sozinho, e o texto não perde nitidez quando a tela se
    /// agita. É a leitura direta de "qualidade excelente e tamanho bem pequeno".
    ///
    /// É este número, não `target_bitrate`, que governa o tamanho do arquivo em
    /// toda máquina cujo encoder aceita o modo qualidade.
    const ENCODER_QUALITY: u32 = 62;

    fn pack_ratio(high: u32, low: u32) -> u64 {
        (u64::from(high) << 32) | u64::from(low)
    }

    /// COM e Media Foundation vivos enquanto a thread de gravação existir.
    ///
    /// Declare esta guarda **antes** de qualquer objeto COM da thread: o Rust
    /// solta na ordem inversa, então ela é a última a cair e nenhum ponteiro
    /// sobrevive ao desligamento da plataforma. `spawn_blocking` reaproveita
    /// threads do pool entre tarefas, e um apartamento vazado ali contaminaria a
    /// próxima — por isso a gravação roda em `std::thread` própria.
    pub struct MediaRuntime {
        com_initialized: bool,
    }

    impl MediaRuntime {
        pub fn enter() -> AppResult<Self> {
            // SAFETY: chamada uma única vez por thread, antes de qualquer objeto
            // COM, e desfeita no `Drop` desta mesma thread.
            let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            // `RPC_E_CHANGED_MODE` significa que a thread já tem um apartamento
            // de outro tipo: nesse caso não iniciamos e também não desfazemos.
            let com_initialized = com.is_ok();
            if !com_initialized && com != RPC_E_CHANGED_MODE {
                return Err(AppError::capture_unavailable(
                    "O subsistema de mídia do Windows não pôde ser iniciado.",
                ));
            }
            unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL) }.map_err(|_| {
                if com_initialized {
                    unsafe { CoUninitialize() };
                }
                AppError::new(
                    "video_encoder_unavailable",
                    "O Media Foundation não está disponível nesta instalação do Windows.",
                    true,
                )
            })?;
            Ok(Self { com_initialized })
        }
    }

    impl Drop for MediaRuntime {
        fn drop(&mut self) {
            // SAFETY: espelha exatamente o que `enter` iniciou nesta thread.
            unsafe {
                let _ = MFShutdown();
                if self.com_initialized {
                    CoUninitialize();
                }
            }
        }
    }

    fn encoder_unavailable(context: &str) -> AppError {
        AppError::new(
            "video_encoder_unavailable",
            format!("O Windows desta máquina não ofereceu o encoder de vídeo H.264 ({context})."),
            true,
        )
    }

    fn create_attributes(capacity: u32) -> AppResult<IMFAttributes> {
        let mut attributes = None;
        unsafe { MFCreateAttributes(&mut attributes, capacity) }
            .map_err(|_| encoder_unavailable("atributos"))?;
        attributes.ok_or_else(|| encoder_unavailable("atributos"))
    }

    fn create_media_type() -> AppResult<IMFMediaType> {
        unsafe { MFCreateMediaType() }.map_err(|_| encoder_unavailable("tipo de mídia"))
    }

    /// Escritor do arquivo de vídeo. Uma única thread é dona dele: o sink writer
    /// serializa internamente, mas manter um dono explícito é o que deixa a
    /// ordem dos timestamps auditável.
    pub struct VideoEncoder {
        writer: IMFSinkWriter,
        video_stream: u32,
        audio_stream: u32,
    }

    impl VideoEncoder {
        pub fn create(
            path: &Path,
            width: u32,
            height: u32,
            frames_per_second: u32,
        ) -> AppResult<Self> {
            match unsafe { Self::create_inner(path, width, height, frames_per_second) } {
                Ok(encoder) => Ok(encoder),
                Err(error) => {
                    // BR-video-recording-01: sem encoder não fica arquivo pela
                    // metade para o usuário encontrar depois.
                    let _ = std::fs::remove_file(path);
                    Err(error)
                }
            }
        }

        unsafe fn create_inner(
            path: &Path,
            width: u32,
            height: u32,
            frames_per_second: u32,
        ) -> AppResult<Self> {
            let attributes = create_attributes(4)?;
            unsafe {
                attributes
                    .SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_FMPEG4)
                    .map_err(|_| encoder_unavailable("contêiner fragmentado"))?;
                // Deixa o encoder de hardware entrar quando existe; sem ele o
                // encoder de software do Windows assume.
                let _ = attributes.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1);
            }

            // O throttling do sink writer fica no padrão (ligado): é ele que
            // segura a thread de captura quando o encoder atrasa, em vez de
            // deixar a fila crescer até a memória acabar.
            let byte_stream = unsafe {
                MFCreateFile(
                    MF_ACCESSMODE_WRITE,
                    MF_OPENMODE_FAIL_IF_EXIST,
                    MF_FILEFLAGS_NONE,
                    &HSTRING::from(path.as_os_str()),
                )
            }
            .map_err(|_| {
                AppError::file_unavailable("O arquivo de vídeo não pôde ser criado no disco.")
            })?;

            let writer = unsafe {
                MFCreateSinkWriterFromURL(PCWSTR::null(), Some(&byte_stream), Some(&attributes))
            }
            .map_err(|_| encoder_unavailable("sink writer"))?;

            let video_stream =
                unsafe { Self::add_video_stream(&writer, width, height, frames_per_second)? };
            let audio_stream = unsafe { Self::add_audio_stream(&writer)? };

            unsafe { writer.BeginWriting() }.map_err(|_| encoder_unavailable("início da escrita"))?;

            Ok(Self {
                writer,
                video_stream,
                audio_stream,
            })
        }

        unsafe fn add_video_stream(
            writer: &IMFSinkWriter,
            width: u32,
            height: u32,
            frames_per_second: u32,
        ) -> AppResult<u32> {
            let output = create_media_type()?;
            unsafe {
                output
                    .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
                    .and_then(|()| output.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264))
                    .and_then(|()| {
                        output.SetUINT32(
                            &MF_MT_AVG_BITRATE,
                            target_bitrate(width, height, frames_per_second),
                        )
                    })
                    .and_then(|()| {
                        output.SetUINT32(
                            &MF_MT_INTERLACE_MODE,
                            MFVideoInterlace_Progressive.0 as u32,
                        )
                    })
                    .and_then(|()| {
                        output.SetUINT64(&MF_MT_FRAME_SIZE, pack_ratio(width, height))
                    })
                    .and_then(|()| {
                        output.SetUINT64(&MF_MT_FRAME_RATE, pack_ratio(frames_per_second, 1))
                    })
                    .and_then(|()| output.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_ratio(1, 1)))
                    .map_err(|_| encoder_unavailable("tipo de saída"))?;
                // Perfil High comprime bem melhor texto de tela que Baseline e é
                // aceito nativamente pelos dois mensageiros do PRD.
                let _ = output.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32);
                let _ = output.SetUINT32(
                    &MF_MT_MAX_KEYFRAME_SPACING,
                    frames_per_second.saturating_mul(VIDEO_KEYFRAME_SECONDS).max(1),
                );
            }
            let stream = unsafe { writer.AddStream(&output) }
                .map_err(|_| encoder_unavailable("faixa de vídeo"))?;

            let input = create_media_type()?;
            unsafe {
                input
                    .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
                    .and_then(|()| input.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12))
                    .and_then(|()| {
                        input.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)
                    })
                    .and_then(|()| input.SetUINT64(&MF_MT_FRAME_SIZE, pack_ratio(width, height)))
                    .and_then(|()| {
                        input.SetUINT64(&MF_MT_FRAME_RATE, pack_ratio(frames_per_second, 1))
                    })
                    .and_then(|()| input.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_ratio(1, 1)))
                    .and_then(|()| input.SetUINT32(&MF_MT_DEFAULT_STRIDE, width))
                    .map_err(|_| encoder_unavailable("tipo de entrada"))?;
            }

            let quality = create_attributes(2)?;
            let quality_declared = unsafe {
                quality
                    .SetUINT32(
                        &CODECAPI_AVEncCommonRateControlMode,
                        eAVEncCommonRateControlMode_Quality.0 as u32,
                    )
                    .and_then(|()| quality.SetUINT32(&CODECAPI_AVEncCommonQuality, ENCODER_QUALITY))
                    .is_ok()
            };
            let configured = quality_declared
                && unsafe { writer.SetInputMediaType(stream, &input, Some(&quality)) }.is_ok();
            if !configured {
                // Encoder que não aceita controle por qualidade fica no bitrate
                // médio declarado acima; o vídeo continua saindo.
                unsafe { writer.SetInputMediaType(stream, &input, None) }
                    .map_err(|_| encoder_unavailable("negociação NV12 → H.264"))?;
            }
            Ok(stream)
        }

        unsafe fn add_audio_stream(writer: &IMFSinkWriter) -> AppResult<u32> {
            let bytes_per_frame = AUDIO_CHANNELS * (AUDIO_BITS_PER_SAMPLE / 8);
            let output = create_media_type()?;
            unsafe {
                output
                    .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)
                    .and_then(|()| output.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC))
                    .and_then(|()| {
                        output.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, AUDIO_BITS_PER_SAMPLE)
                    })
                    .and_then(|()| {
                        output.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, AUDIO_SAMPLE_RATE)
                    })
                    .and_then(|()| output.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, AUDIO_CHANNELS))
                    .and_then(|()| {
                        output.SetUINT32(
                            &MF_MT_AUDIO_AVG_BYTES_PER_SECOND,
                            AUDIO_BYTES_PER_SECOND,
                        )
                    })
                    .map_err(|_| encoder_unavailable("tipo de saída de áudio"))?;
            }
            let stream = unsafe { writer.AddStream(&output) }
                .map_err(|_| encoder_unavailable("faixa de áudio"))?;

            let input = create_media_type()?;
            unsafe {
                input
                    .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)
                    .and_then(|()| input.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM))
                    .and_then(|()| {
                        input.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, AUDIO_BITS_PER_SAMPLE)
                    })
                    .and_then(|()| {
                        input.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, AUDIO_SAMPLE_RATE)
                    })
                    .and_then(|()| input.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, AUDIO_CHANNELS))
                    .and_then(|()| input.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, bytes_per_frame))
                    .and_then(|()| {
                        input.SetUINT32(
                            &MF_MT_AUDIO_AVG_BYTES_PER_SECOND,
                            AUDIO_SAMPLE_RATE * bytes_per_frame,
                        )
                    })
                    .and_then(|()| input.SetUINT32(&MF_MT_ALL_SAMPLES_INDEPENDENT, 1))
                    .map_err(|_| encoder_unavailable("tipo de entrada de áudio"))?;
            }
            unsafe { writer.SetInputMediaType(stream, &input, None) }
                .map_err(|_| encoder_unavailable("negociação PCM → AAC"))?;
            Ok(stream)
        }

        pub fn write_video(
            &self,
            nv12: &[u8],
            timestamp_100ns: i64,
            duration_100ns: i64,
        ) -> AppResult<()> {
            self.write_sample(self.video_stream, nv12, timestamp_100ns, duration_100ns)
        }

        pub fn write_audio(
            &self,
            pcm: &[u8],
            timestamp_100ns: i64,
            duration_100ns: i64,
        ) -> AppResult<()> {
            if pcm.is_empty() {
                return Ok(());
            }
            self.write_sample(self.audio_stream, pcm, timestamp_100ns, duration_100ns)
        }

        fn write_sample(
            &self,
            stream: u32,
            payload: &[u8],
            timestamp_100ns: i64,
            duration_100ns: i64,
        ) -> AppResult<()> {
            let length = u32::try_from(payload.len()).map_err(|_| {
                AppError::capture_unavailable("O frame excede o limite aceito pelo encoder.")
            })?;
            unsafe {
                let buffer = MFCreateMemoryBuffer(length)
                    .map_err(|_| encoder_unavailable("buffer de amostra"))?;
                let mut destination: *mut u8 = std::ptr::null_mut();
                buffer
                    .Lock(&mut destination, None, None)
                    .map_err(|_| encoder_unavailable("trava do buffer"))?;
                if destination.is_null() {
                    let _ = buffer.Unlock();
                    return Err(encoder_unavailable("buffer nulo"));
                }
                // SAFETY: `Lock` garantiu `length` bytes graváveis e a origem tem
                // exatamente esse tamanho; o destino é solto logo abaixo.
                std::ptr::copy_nonoverlapping(payload.as_ptr(), destination, payload.len());
                buffer
                    .Unlock()
                    .map_err(|_| encoder_unavailable("liberação do buffer"))?;
                buffer
                    .SetCurrentLength(length)
                    .map_err(|_| encoder_unavailable("tamanho da amostra"))?;

                let sample =
                    MFCreateSample().map_err(|_| encoder_unavailable("amostra de mídia"))?;
                sample
                    .AddBuffer(&buffer)
                    .and_then(|()| sample.SetSampleTime(timestamp_100ns))
                    .and_then(|()| sample.SetSampleDuration(duration_100ns.max(1)))
                    .map_err(|_| encoder_unavailable("montagem da amostra"))?;
                self.writer.WriteSample(stream, &sample).map_err(|_| {
                    AppError::new(
                        "video_write_failed",
                        "O encoder recusou um trecho da gravação; o arquivo foi preservado até aqui.",
                        true,
                    )
                })?;
            }
            Ok(())
        }

        /// Fecha o arquivo. Falhar aqui não invalida o que já está em disco: o
        /// contêiner é fragmentado justamente para isso.
        pub fn finalize(self) -> AppResult<()> {
            unsafe { self.writer.Finalize() }.map_err(|_| {
                AppError::new(
                    "video_finalize_failed",
                    "O fechamento do arquivo falhou; o vídeo gravado até aqui continua reproduzível.",
                    true,
                )
            })
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub use fallback::{MediaRuntime, VideoEncoder};

#[cfg(not(target_os = "windows"))]
mod fallback {
    use super::{AppError, AppResult, Path};

    pub struct MediaRuntime;

    impl MediaRuntime {
        pub fn enter() -> AppResult<Self> {
            Err(AppError::capture_unavailable(
                "A gravação de vídeo existe apenas no aplicativo Windows.",
            ))
        }
    }

    pub struct VideoEncoder;

    impl VideoEncoder {
        pub fn create(_path: &Path, _width: u32, _height: u32, _fps: u32) -> AppResult<Self> {
            Err(AppError::capture_unavailable(
                "A gravação de vídeo existe apenas no aplicativo Windows.",
            ))
        }

        pub fn write_video(&self, _nv12: &[u8], _timestamp: i64, _duration: i64) -> AppResult<()> {
            Ok(())
        }

        pub fn write_audio(&self, _pcm: &[u8], _timestamp: i64, _duration: i64) -> AppResult<()> {
            Ok(())
        }

        pub fn finalize(self) -> AppResult<()> {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bitrate_follows_the_recorded_area_inside_a_shipping_envelope() {
        // Região pequena: o piso protege a legibilidade do texto.
        assert_eq!(target_bitrate(320, 240, VIDEO_FRAMES_PER_SECOND), 600_000);
        // 720p: perto de 690 kbps, que dá um minuto bem abaixo dos 10 MB de
        // AC-video-recording-07 quando a tela é de trabalho.
        assert_eq!(target_bitrate(1_280, 720, VIDEO_FRAMES_PER_SECOND), 691_200);
        // Região enorme: o teto evita pedir mais banda do que os mensageiros
        // reproduzem.
        assert_eq!(target_bitrate(3_840, 2_160, VIDEO_FRAMES_PER_SECOND), 4_000_000);
    }

    /// O AAC do Media Foundation só aceita quatro médias a 48 kHz. Um valor fora
    /// dessa lista não falha em compilação nem em teste de unidade: falha ao
    /// negociar o stream, e a gravação sai muda. Este teste é o guarda-corpo.
    #[test]
    fn the_audio_average_is_one_the_media_foundation_aac_encoder_accepts() {
        const SUPPORTED_BYTES_PER_SECOND: [u32; 4] = [12_000, 16_000, 20_000, 24_000];
        assert!(
            SUPPORTED_BYTES_PER_SECOND.contains(&AUDIO_BYTES_PER_SECOND),
            "{AUDIO_BYTES_PER_SECOND} B/s não é uma média que o AAC do MF negocia a \
             {AUDIO_SAMPLE_RATE} Hz; o áudio sairia mudo"
        );
    }

    /// O alinhamento vem do relógio, não de uma soma por tique: em dez minutos a
    /// diferença entre as duas contas é audível.
    #[test]
    fn the_audio_timeline_is_derived_from_the_clock_instead_of_accumulated() {
        assert_eq!(audio_frames_until(0), 0);
        assert_eq!(audio_frames_until(-5), 0);
        assert_eq!(audio_frames_until(HUNDRED_NANOS_PER_SECOND), 48_000);
        assert_eq!(
            audio_frames_until(HUNDRED_NANOS_PER_SECOND * 600),
            28_800_000
        );
        // Um intervalo que não fecha em amostra inteira não perde o resto: a
        // próxima chamada recupera, porque a conta é sempre absoluta.
        assert_eq!(audio_frames_until(1), 0);
        assert_eq!(audio_frames_until(209), 1);
    }

    #[test]
    fn a_pcm_block_is_two_bytes_per_channel_per_sample() {
        assert_eq!(pcm_len_for_frames(0), 0);
        assert_eq!(pcm_len_for_frames(48_000), 192_000);
    }
}
