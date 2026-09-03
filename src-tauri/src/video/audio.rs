//! Áudio do sistema e do microfone na mesma gravação (D2).
//!
//! Uma decisão governa este arquivo: **o mixer é guiado pela linha do tempo, não
//! pelas fontes**. A cada tique ele produz exatamente as amostras que faltam
//! para alcançar o relógio e completa o que não veio com silêncio. Isso resolve
//! de uma vez quatro casos que, tratados um a um, viram quatro caminhos
//! especiais: loopback mudo (o Windows não entrega pacote quando nada toca),
//! deriva entre o relógio de áudio e o de vídeo, fonte ausente desde o começo e
//! fonte desconectada no meio. Em todos eles o arquivo continua com áudio
//! contínuo e alinhado à imagem (RULE-video-recording-09).
//!
//! O microfone é convertido pelo próprio motor de áudio do Windows para a taxa
//! do loopback (`AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM`): nenhum resampler escrito
//! à mão entra no caminho de produção.

use std::collections::VecDeque;

use crate::video::{
    AudioSource,
    encoder::{AUDIO_CHANNELS, AUDIO_SAMPLE_RATE},
};

/// Teto do que uma fonte pode acumular antes de o mixer consumir: dois segundos.
/// Suficiente para absorver um encoder momentaneamente atrasado, pequeno o
/// bastante para que uma fonte que ninguém consome não vire memória crescente.
pub const MAX_BUFFERED_FRAMES: usize = (AUDIO_SAMPLE_RATE as usize) * 2;

/// Amostras (não quadros) que um buffer pode guardar.
fn max_buffered_samples() -> usize {
    MAX_BUFFERED_FRAMES * AUDIO_CHANNELS as usize
}

/// Buffer de uma fonte. Interleaved estéreo, i16, já na taxa do arquivo.
#[derive(Debug, Default)]
pub struct SourceBuffer {
    samples: VecDeque<i16>,
}

impl SourceBuffer {
    pub fn len_frames(&self) -> usize {
        self.samples.len() / AUDIO_CHANNELS as usize
    }

    /// Acrescenta o que a fonte entregou. Passar do teto descarta o **mais
    /// antigo**: numa gravação ao vivo o presente vale mais do que um trecho
    /// represado que já saiu de sincronia com a imagem.
    pub fn push(&mut self, samples: &[i16]) {
        self.samples.extend(samples.iter().copied());
        let ceiling = max_buffered_samples();
        while self.samples.len() > ceiling {
            self.samples.pop_front();
        }
    }

    /// Retira exatamente `frames` quadros, completando com silêncio o que não
    /// existe. É o coração do mixer guiado pela linha do tempo.
    ///
    /// `muted` descarta as amostras em vez de guardá-las: ao desligar o mudo o
    /// operador ouve o que está acontecendo, não o trecho que ficou represado.
    pub fn take(&mut self, frames: usize, muted: bool) -> Vec<i16> {
        let wanted = frames * AUDIO_CHANNELS as usize;
        let available = self.samples.len().min(wanted);
        let mut out = Vec::with_capacity(wanted);
        for _ in 0..available {
            out.push(self.samples.pop_front().unwrap_or(0));
        }
        out.resize(wanted, 0);
        if muted {
            return vec![0_i16; wanted];
        }
        out
    }
}

/// Soma duas fontes em ponto flutuante e corta no limite do i16.
///
/// Somar sem atenuar preserva o volume de cada fonte quando só uma está falando,
/// que é o caso normal — atenuar sempre deixaria a narração baixa só porque a
/// outra fonte existe. O corte só aparece quando as duas estão altas ao mesmo
/// tempo, e é preferível a um áudio permanentemente fraco.
pub fn mix(first: &[i16], second: &[i16]) -> Vec<i16> {
    let length = first.len().max(second.len());
    let mut out = Vec::with_capacity(length);
    for index in 0..length {
        let left = f32::from(first.get(index).copied().unwrap_or(0));
        let right = f32::from(second.get(index).copied().unwrap_or(0));
        let sum = (left + right).clamp(f32::from(i16::MIN), f32::from(i16::MAX));
        out.push(sum as i16);
    }
    out
}

/// PCM little-endian, que é o formato de entrada declarado ao sink writer.
pub fn to_pcm_bytes(samples: &[i16]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(samples.len() * 2);
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

/// Mensagem da fonte que não pôde ser aberta. O microfone bloqueado pela
/// política de privacidade do Windows tem texto próprio porque a ação do
/// operador é diferente: não é um dispositivo ausente, é uma permissão.
pub fn unavailable_message(source: AudioSource, access_denied: bool) -> String {
    match (source, access_denied) {
        (AudioSource::Microphone, true) => {
            "O Windows está bloqueando o acesso ao microfone. Libere em Privacidade e segurança → Microfone."
                .to_string()
        }
        (AudioSource::Microphone, false) => {
            "Nenhum microfone padrão disponível; a gravação segue sem narração.".to_string()
        }
        (AudioSource::System, true) => {
            "O Windows está bloqueando a captura do áudio do sistema.".to_string()
        }
        (AudioSource::System, false) => {
            "Nenhum dispositivo de saída disponível; a gravação segue sem o som da máquina."
                .to_string()
        }
    }
}

#[cfg(target_os = "windows")]
pub use platform::AudioCapture;

#[cfg(target_os = "windows")]
mod platform {
    use super::{AUDIO_CHANNELS, AUDIO_SAMPLE_RATE, SourceBuffer, mix, to_pcm_bytes};
    use crate::video::{AudioControl, AudioSource, audio::unavailable_message};

    use std::slice;

    use windows::{
        Win32::Foundation::E_ACCESSDENIED,
        Win32::Media::Audio::{
            AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_LOOPBACK,
            AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, EDataFlow, IAudioCaptureClient, IAudioClient,
            IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX, WAVE_FORMAT_PCM, eCapture,
            eConsole, eRender,
        },
        Win32::System::Com::{CLSCTX_ALL, CoCreateInstance},
    };

    /// Buffer pedido ao motor de áudio: 200 ms. O mixer consome a cada quadro de
    /// vídeo (~33 ms), então isto é folga, não latência.
    const ENGINE_BUFFER_100NS: i64 = 2_000_000;

    fn wave_format() -> WAVEFORMATEX {
        let channels = AUDIO_CHANNELS as u16;
        let bits = 16_u16;
        let block_align = channels * (bits / 8);
        WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: channels,
            nSamplesPerSec: AUDIO_SAMPLE_RATE,
            nAvgBytesPerSec: AUDIO_SAMPLE_RATE * u32::from(block_align),
            nBlockAlign: block_align,
            wBitsPerSample: bits,
            cbSize: 0,
        }
    }

    struct Client {
        client: IAudioClient,
        capture: IAudioCaptureClient,
        buffer: SourceBuffer,
    }

    impl Client {
        /// Abre uma fonte. Devolve `Err(access_denied)` em vez de um erro
        /// completo porque o chamador nunca falha por causa disto: a fonte
        /// apenas fica indisponível (RULE-video-recording-03).
        fn open(flow: EDataFlow, loopback: bool) -> Result<Self, bool> {
            let format = wave_format();
            // SAFETY: o apartamento COM da thread já foi iniciado por
            // `MediaRuntime::enter`, e `format` vive por toda a chamada.
            unsafe {
                let enumerator: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                        .map_err(|error| error.code() == E_ACCESSDENIED)?;
                let device = enumerator
                    .GetDefaultAudioEndpoint(flow, eConsole)
                    .map_err(|error| error.code() == E_ACCESSDENIED)?;
                let client: IAudioClient = device
                    .Activate(CLSCTX_ALL, None)
                    .map_err(|error| error.code() == E_ACCESSDENIED)?;
                // `AUTOCONVERTPCM` + `SRC_DEFAULT_QUALITY` deixam o próprio motor
                // do Windows converter taxa e canais para o formato do arquivo.
                // É o que dispensa um resampler escrito à mão no caminho de
                // produção e o que faz as duas fontes chegarem já alinhadas.
                let mut flags = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                    | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
                if loopback {
                    flags |= AUDCLNT_STREAMFLAGS_LOOPBACK;
                }
                client
                    .Initialize(
                        AUDCLNT_SHAREMODE_SHARED,
                        flags,
                        ENGINE_BUFFER_100NS,
                        0,
                        &format,
                        None,
                    )
                    .map_err(|error| error.code() == E_ACCESSDENIED)?;
                let capture: IAudioCaptureClient = client
                    .GetService()
                    .map_err(|error| error.code() == E_ACCESSDENIED)?;
                client
                    .Start()
                    .map_err(|error| error.code() == E_ACCESSDENIED)?;
                Ok(Self {
                    client,
                    capture,
                    buffer: SourceBuffer::default(),
                })
            }
        }

        /// Drena os pacotes que o motor acumulou. Um pacote marcado como
        /// silencioso entra como zeros — o Windows sinaliza silêncio em vez de
        /// entregar amostras nulas, e ignorá-lo abriria um buraco na linha do
        /// tempo do áudio.
        fn pump(&mut self) -> bool {
            // SAFETY: cada `GetBuffer` bem-sucedido é seguido de `ReleaseBuffer`
            // com a mesma contagem, e o slice não sobrevive ao release.
            unsafe {
                loop {
                    let Ok(packet) = self.capture.GetNextPacketSize() else {
                        return false;
                    };
                    if packet == 0 {
                        return true;
                    }
                    let mut data = std::ptr::null_mut();
                    let mut frames = 0_u32;
                    let mut flags = 0_u32;
                    if self
                        .capture
                        .GetBuffer(&mut data, &mut frames, &mut flags, None, None)
                        .is_err()
                    {
                        return false;
                    }
                    let samples = frames as usize * AUDIO_CHANNELS as usize;
                    if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                        self.buffer.push(&vec![0_i16; samples]);
                    } else {
                        let view = slice::from_raw_parts(data.cast::<i16>(), samples);
                        self.buffer.push(view);
                    }
                    if self.capture.ReleaseBuffer(frames).is_err() {
                        return false;
                    }
                }
            }
        }
    }

    impl Drop for Client {
        fn drop(&mut self) {
            // SAFETY: o cliente ainda é válido; parar é idempotente.
            unsafe {
                let _ = self.client.Stop();
            }
        }
    }

    /// As duas fontes vistas como uma só faixa. Nunca falha ao ser criada: uma
    /// fonte que não abre fica registrada como indisponível e a gravação segue.
    pub struct AudioCapture {
        system: Option<Client>,
        microphone: Option<Client>,
    }

    impl AudioCapture {
        pub fn start(control: &AudioControl) -> Self {
            let system = Self::open_source(control, AudioSource::System, eRender, true);
            let microphone =
                Self::open_source(control, AudioSource::Microphone, eCapture, false);
            Self { system, microphone }
        }

        fn open_source(
            control: &AudioControl,
            source: AudioSource,
            flow: EDataFlow,
            loopback: bool,
        ) -> Option<Client> {
            match Client::open(flow, loopback) {
                Ok(client) => {
                    control.publish_availability(source, true, None);
                    Some(client)
                }
                Err(access_denied) => {
                    control.publish_availability(
                        source,
                        false,
                        Some(unavailable_message(source, access_denied)),
                    );
                    None
                }
            }
        }

        /// Produz exatamente `frames` quadros de PCM, mixados e alinhados ao
        /// relógio. Uma fonte que parou de responder é fechada e marcada como
        /// indisponível sem interromper a gravação (BR-video-recording-02/03).
        pub fn take_pcm(&mut self, frames: usize, control: &AudioControl) -> Vec<u8> {
            let system = self.pump_and_take(AudioSource::System, frames, control);
            let microphone = self.pump_and_take(AudioSource::Microphone, frames, control);
            to_pcm_bytes(&mix(&system, &microphone))
        }

        fn pump_and_take(
            &mut self,
            source: AudioSource,
            frames: usize,
            control: &AudioControl,
        ) -> Vec<i16> {
            let muted = control.is_muted(source);
            let slot = match source {
                AudioSource::System => &mut self.system,
                AudioSource::Microphone => &mut self.microphone,
            };
            let Some(client) = slot.as_mut() else {
                return vec![0_i16; frames * AUDIO_CHANNELS as usize];
            };
            if !client.pump() {
                // O dispositivo sumiu no meio da gravação. A faixa continua,
                // preenchida com silêncio a partir daqui.
                *slot = None;
                control.publish_availability(
                    source,
                    false,
                    Some(match source {
                        AudioSource::Microphone => {
                            "O microfone foi desconectado; a gravação seguiu sem ele.".to_string()
                        }
                        AudioSource::System => {
                            "O dispositivo de saída mudou; a gravação seguiu sem o som da máquina."
                                .to_string()
                        }
                    }),
                );
                return vec![0_i16; frames * AUDIO_CHANNELS as usize];
            }
            client.buffer.take(frames, muted)
        }
    }
}

/// Fora do Windows não há WASAPI. A faixa continua existindo, preenchida com
/// silêncio, para que o arquivo tenha a mesma forma em qualquer alvo.
#[cfg(not(target_os = "windows"))]
pub use fallback::AudioCapture;

#[cfg(not(target_os = "windows"))]
mod fallback {
    use super::{AUDIO_CHANNELS, AudioSource, to_pcm_bytes, unavailable_message};
    use crate::video::AudioControl;

    pub struct AudioCapture;

    impl AudioCapture {
        pub fn start(control: &AudioControl) -> Self {
            for source in [AudioSource::System, AudioSource::Microphone] {
                control.publish_availability(source, false, Some(unavailable_message(source, false)));
            }
            Self
        }

        pub fn take_pcm(&mut self, frames: usize, _control: &AudioControl) -> Vec<u8> {
            to_pcm_bytes(&vec![0_i16; frames * AUDIO_CHANNELS as usize])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::AudioControl;

    fn stereo(values: &[i16]) -> Vec<i16> {
        values.iter().flat_map(|value| [*value, *value]).collect()
    }

    /// O caso que faz o resto ser simples: a fonte entregou menos do que a linha
    /// do tempo pediu. O que falta vira silêncio, e o alinhamento com a imagem
    /// sobrevive (RULE-video-recording-09).
    #[test]
    fn a_source_that_falls_behind_is_padded_with_silence_instead_of_shifting_the_track() {
        let mut buffer = SourceBuffer::default();
        buffer.push(&stereo(&[100, 200]));
        let taken = buffer.take(4, false);
        assert_eq!(taken.len(), 4 * AUDIO_CHANNELS as usize);
        assert_eq!(&taken[..4], &[100, 100, 200, 200]);
        assert!(taken[4..].iter().all(|sample| *sample == 0));
        assert_eq!(buffer.len_frames(), 0);
    }

    /// Loopback mudo: o Windows simplesmente não entrega pacote quando nada
    /// toca. Sem o preenchimento, dez minutos de silêncio encurtariam a faixa.
    #[test]
    fn a_silent_source_still_produces_exactly_the_frames_the_clock_asked_for() {
        let mut buffer = SourceBuffer::default();
        let taken = buffer.take(480, false);
        assert_eq!(taken.len(), 480 * AUDIO_CHANNELS as usize);
        assert!(taken.iter().all(|sample| *sample == 0));
    }

    /// BR-video-recording-04: silenciar tira aquela fonte do arquivo a partir
    /// daquele ponto, sem interromper a gravação e sem represar áudio antigo.
    #[test]
    fn muting_removes_the_source_from_the_file_without_queueing_it_for_later() {
        let mut buffer = SourceBuffer::default();
        buffer.push(&stereo(&[500, 600]));
        let muted = buffer.take(2, true);
        assert!(muted.iter().all(|sample| *sample == 0));
        // As amostras silenciadas foram descartadas: desligar o mudo entrega o
        // presente, não o trecho que passou.
        assert_eq!(buffer.len_frames(), 0);
    }

    #[test]
    fn a_stalled_source_never_grows_past_the_ceiling() {
        let mut buffer = SourceBuffer::default();
        buffer.push(&vec![7_i16; max_buffered_samples() * 2]);
        assert_eq!(buffer.len_frames(), MAX_BUFFERED_FRAMES);
    }

    /// Somar sem atenuar mantém o volume de cada fonte quando só uma fala.
    #[test]
    fn mixing_keeps_each_source_at_its_own_level() {
        assert_eq!(mix(&[1_000, 0], &[0, 2_000]), vec![1_000, 2_000]);
        assert_eq!(mix(&[1_000], &[500]), vec![1_500]);
    }

    /// Duas fontes altas ao mesmo tempo cortam no limite em vez de dar a volta,
    /// que viraria estalo.
    #[test]
    fn two_loud_sources_clip_instead_of_wrapping_around() {
        assert_eq!(mix(&[30_000], &[30_000]), vec![i16::MAX]);
        assert_eq!(mix(&[-30_000], &[-30_000]), vec![i16::MIN]);
    }

    #[test]
    fn pcm_leaves_the_mixer_little_endian_as_the_sink_writer_declared() {
        assert_eq!(to_pcm_bytes(&[1, -2]), vec![0x01, 0x00, 0xFE, 0xFF]);
    }

    /// AC-video-recording-05: microfone bloqueado pela política do Windows não é
    /// "dispositivo ausente"; a ação do operador é outra.
    #[test]
    fn a_microphone_blocked_by_windows_policy_says_what_to_do_about_it() {
        let denied = unavailable_message(AudioSource::Microphone, true);
        assert!(denied.contains("Privacidade"));
        assert_ne!(denied, unavailable_message(AudioSource::Microphone, false));
    }

    /// RULE-video-recording-03: uma fonte indisponível é registrada, nunca
    /// impeditiva — e o mudo escolhido pelo operador sobrevive à publicação.
    #[test]
    fn an_unavailable_source_is_recorded_without_clearing_the_operator_choice() {
        let control = AudioControl::default();
        control.set_muted(AudioSource::Microphone, true);
        control.publish_availability(AudioSource::Microphone, false, Some("sumiu".to_string()));

        let state = control
            .snapshot()
            .into_iter()
            .find(|state| state.source == AudioSource::Microphone)
            .unwrap();
        assert!(!state.available);
        assert!(state.muted, "o mudo é decisão do operador, não da disponibilidade");
        assert_eq!(state.detail.as_deref(), Some("sumiu"));
    }

    /// O catálogo registra as fontes que de fato entraram no arquivo.
    #[test]
    fn only_available_and_unmuted_sources_are_recorded_in_the_catalog() {
        let control = AudioControl::default();
        control.publish_availability(AudioSource::System, true, None);
        control.publish_availability(AudioSource::Microphone, true, None);
        control.set_muted(AudioSource::Microphone, true);
        assert_eq!(control.recorded_labels(), vec!["Sistema".to_string()]);
    }
}
