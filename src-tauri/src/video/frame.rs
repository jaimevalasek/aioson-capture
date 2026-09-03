//! Conversões de pixel da gravação de vídeo.
//!
//! Tudo aqui é puro: recebe bytes e devolve bytes. A duplicação de desktop, o
//! encoder e o relógio ficam de fora, então cada regra abaixo é verificável sem
//! placa de vídeo.

use crate::{
    AppError, AppResult,
    capture::geometry::{DisplayRotation, MIN_SELECTION_EDGE, PhysicalRect},
};

/// Frame BGRA já recortado na região e já na orientação do desktop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BgraFrame {
    pub pixels: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl BgraFrame {
    pub fn new(width: u32, height: u32) -> AppResult<Self> {
        let length = bgra_len(width, height)?;
        Ok(Self {
            pixels: vec![0_u8; length],
            width,
            height,
        })
    }
}

/// Bytes de um frame BGRA sem padding de linha.
pub fn bgra_len(width: u32, height: u32) -> AppResult<usize> {
    usize::try_from(width)
        .ok()
        .and_then(|value| value.checked_mul(usize::try_from(height).ok()?))
        .and_then(|value| value.checked_mul(4))
        .filter(|value| *value > 0)
        .ok_or_else(|| AppError::capture_unavailable("A região excede o limite de memória."))
}

/// Bytes de um frame NV12: um plano de luminância inteiro mais meio plano de
/// crominância entrelaçada.
pub fn nv12_len(width: u32, height: u32) -> AppResult<usize> {
    let luma = usize::try_from(width)
        .ok()
        .and_then(|value| value.checked_mul(usize::try_from(height).ok()?))
        .filter(|value| *value > 0)
        .ok_or_else(|| AppError::capture_unavailable("A região excede o limite de memória."))?;
    luma.checked_add(luma / 2)
        .ok_or_else(|| AppError::capture_unavailable("A região excede o limite de memória."))
}

/// NV12 amostra a crominância em blocos 2x2, então largura e altura precisam ser
/// pares. Arredondar para baixo nunca empurra uma seleção válida abaixo do
/// mínimo porque `MIN_SELECTION_EDGE` já é par, e tirar até um pixel é o que
/// evita a faixa preta que o encoder acrescentaria para completar o bloco.
pub fn even_region(region: PhysicalRect) -> AppResult<PhysicalRect> {
    let width = region.width & !1;
    let height = region.height & !1;
    if width < MIN_SELECTION_EDGE || height < MIN_SELECTION_EDGE {
        return Err(AppError::invalid_selection(format!(
            "Selecione pelo menos {MIN_SELECTION_EDGE} × {MIN_SELECTION_EDGE} pixels para gravar em vídeo."
        )));
    }
    Ok(PhysicalRect {
        x: region.x,
        y: region.y,
        width,
        height,
    })
}

/// Tamanho do desktop entregue por um display girado: em 90° e 270° o painel
/// físico e a área do desktop trocam de eixo.
pub fn desktop_extent(
    texture_width: u32,
    texture_height: u32,
    rotation: DisplayRotation,
) -> (u32, u32) {
    match rotation {
        DisplayRotation::Identity | DisplayRotation::Rotate180 => (texture_width, texture_height),
        DisplayRotation::Rotate90 | DisplayRotation::Rotate270 => (texture_height, texture_width),
    }
}

/// Recorta a região pedida direto da textura entregue pela duplicação e a
/// devolve na orientação do desktop.
///
/// A duplicação entrega o painel físico; num display girado o desktop é essa
/// textura rotacionada. Em vez de girar a tela inteira a cada frame e depois
/// recortar, o mapeamento inverso abaixo lê apenas os pixels que a região
/// realmente ocupa — o custo passa a ser o da região, não o do monitor.
///
/// `region` está em coordenadas do desktop locais ao output: origem no canto
/// superior esquerdo do display, não da mesa virtual.
pub fn crop_rotate_bgra(
    source: &[u8],
    texture_width: u32,
    texture_height: u32,
    row_pitch: usize,
    rotation: DisplayRotation,
    region: PhysicalRect,
) -> AppResult<BgraFrame> {
    let (desktop_width, desktop_height) = desktop_extent(texture_width, texture_height, rotation);
    let desktop = PhysicalRect {
        x: 0,
        y: 0,
        width: desktop_width,
        height: desktop_height,
    };
    if region.x < 0 || region.y < 0 || region.width == 0 || region.height == 0 {
        return Err(AppError::target_lost(
            "A região deixou de caber no display gravado.",
        ));
    }
    if !desktop.contains(region) {
        return Err(AppError::target_lost(
            "A região deixou de caber no display gravado.",
        ));
    }
    let source_row_bytes = usize::try_from(texture_width)
        .ok()
        .and_then(|value| value.checked_mul(4))
        .ok_or_else(|| AppError::capture_unavailable("Dimensões de frame inválidas."))?;
    let required = row_pitch
        .checked_mul(usize::try_from(texture_height).unwrap_or(usize::MAX))
        .ok_or_else(|| AppError::capture_unavailable("Buffer de frame inválido."))?;
    if row_pitch < source_row_bytes || source.len() < required {
        return Err(AppError::capture_unavailable(
            "O driver retornou um frame incompleto.",
        ));
    }

    let mut frame = BgraFrame::new(region.width, region.height)?;
    let destination_row_bytes = usize::try_from(region.width).unwrap_or(0) * 4;
    let origin_x = usize::try_from(region.x).unwrap_or(0);
    let origin_y = usize::try_from(region.y).unwrap_or(0);

    if rotation == DisplayRotation::Identity {
        // Sem rotação a região é contígua por linha: copiar a linha inteira em
        // vez de pixel a pixel é o que sustenta trinta frames por segundo.
        for row in 0..usize::try_from(region.height).unwrap_or(0) {
            let start = (origin_y + row) * row_pitch + origin_x * 4;
            let destination = row * destination_row_bytes;
            frame.pixels[destination..destination + destination_row_bytes]
                .copy_from_slice(&source[start..start + destination_row_bytes]);
        }
        return Ok(frame);
    }

    let texture_last_x = usize::try_from(texture_width).unwrap_or(1).saturating_sub(1);
    let texture_last_y = usize::try_from(texture_height)
        .unwrap_or(1)
        .saturating_sub(1);
    for row in 0..usize::try_from(region.height).unwrap_or(0) {
        let destination_y = origin_y + row;
        for column in 0..usize::try_from(region.width).unwrap_or(0) {
            let destination_x = origin_x + column;
            let (source_x, source_y) = match rotation {
                DisplayRotation::Identity => (destination_x, destination_y),
                DisplayRotation::Rotate90 => (destination_y, texture_last_y - destination_x),
                DisplayRotation::Rotate180 => {
                    (texture_last_x - destination_x, texture_last_y - destination_y)
                }
                DisplayRotation::Rotate270 => (texture_last_x - destination_y, destination_x),
            };
            let start = source_y * row_pitch + source_x * 4;
            let destination = row * destination_row_bytes + column * 4;
            frame.pixels[destination..destination + 4].copy_from_slice(&source[start..start + 4]);
        }
    }
    Ok(frame)
}

// BT.709 em faixa limitada (16-235 / 16-240) porque é o que todo player e todo
// mensageiro assume ao abrir um MP4 H.264 sem metadado explícito de matriz.
// Os coeficientes estão em ponto fixo de 8 bits; os de crominância somam
// exatamente zero para que cinza continue cinza em vez de escorregar um passo.
const LUMA_OFFSET: i32 = 16;
const CHROMA_OFFSET: i32 = 128;

fn luma_from_rgb(red: i32, green: i32, blue: i32) -> u8 {
    let value = LUMA_OFFSET + ((47 * red + 157 * green + 16 * blue + 128) >> 8);
    value.clamp(16, 235) as u8
}

fn chroma_from_rgb(red: i32, green: i32, blue: i32) -> (u8, u8) {
    let blue_difference = CHROMA_OFFSET + ((-26 * red - 86 * green + 112 * blue + 128) >> 8);
    let red_difference = CHROMA_OFFSET + ((112 * red - 102 * green - 10 * blue + 128) >> 8);
    (
        blue_difference.clamp(16, 240) as u8,
        red_difference.clamp(16, 240) as u8,
    )
}

/// Converte o frame para NV12 reaproveitando o buffer de saída: a gravação chama
/// isto trinta vezes por segundo, e alocar um plano novo a cada frame é o tipo
/// de custo que reaparece como engasgo na imagem.
pub fn bgra_to_nv12(frame: &BgraFrame, output: &mut Vec<u8>) -> AppResult<()> {
    if frame.width % 2 != 0 || frame.height % 2 != 0 {
        return Err(AppError::capture_unavailable(
            "A região precisa ter largura e altura pares para virar vídeo.",
        ));
    }
    if frame.pixels.len() != bgra_len(frame.width, frame.height)? {
        return Err(AppError::capture_unavailable(
            "O frame não contém todos os pixels esperados.",
        ));
    }
    let width = usize::try_from(frame.width).unwrap_or(0);
    let height = usize::try_from(frame.height).unwrap_or(0);
    let luma_length = width * height;
    output.clear();
    output.resize(nv12_len(frame.width, frame.height)?, 0);
    let (luma, chroma) = output.split_at_mut(luma_length);

    for y in 0..height {
        let source_row = y * width * 4;
        let luma_row = y * width;
        for x in 0..width {
            let pixel = source_row + x * 4;
            luma[luma_row + x] = luma_from_rgb(
                i32::from(frame.pixels[pixel + 2]),
                i32::from(frame.pixels[pixel + 1]),
                i32::from(frame.pixels[pixel]),
            );
        }
    }

    // A crominância sai da média do bloco 2x2 em vez de um canto: num texto
    // colorido o canto sozinho serrilha a cor, a média não.
    for block_y in 0..height / 2 {
        let chroma_row = block_y * width;
        for block_x in 0..width / 2 {
            let mut red = 0_i32;
            let mut green = 0_i32;
            let mut blue = 0_i32;
            for offset_y in 0..2 {
                let source_row = (block_y * 2 + offset_y) * width * 4;
                for offset_x in 0..2 {
                    let pixel = source_row + (block_x * 2 + offset_x) * 4;
                    blue += i32::from(frame.pixels[pixel]);
                    green += i32::from(frame.pixels[pixel + 1]);
                    red += i32::from(frame.pixels[pixel + 2]);
                }
            }
            let (blue_difference, red_difference) =
                chroma_from_rgb((red + 2) / 4, (green + 2) / 4, (blue + 2) / 4);
            chroma[chroma_row + block_x * 2] = blue_difference;
            chroma[chroma_row + block_x * 2 + 1] = red_difference;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(width: u32, height: u32, pixel: [u8; 4]) -> BgraFrame {
        BgraFrame {
            pixels: pixel.repeat(usize::try_from(width * height).unwrap()),
            width,
            height,
        }
    }

    fn gradient_texture(width: u32, height: u32, pitch: usize) -> Vec<u8> {
        let mut pixels = vec![0_u8; pitch * usize::try_from(height).unwrap()];
        for y in 0..usize::try_from(height).unwrap() {
            for x in 0..usize::try_from(width).unwrap() {
                let index = y * pitch + x * 4;
                pixels[index] = u8::try_from(x % 256).unwrap();
                pixels[index + 1] = u8::try_from(y % 256).unwrap();
                pixels[index + 2] = 7;
                pixels[index + 3] = 255;
            }
        }
        pixels
    }

    #[test]
    fn an_odd_region_loses_at_most_one_pixel_per_axis() {
        let rounded = even_region(PhysicalRect {
            x: 10,
            y: 20,
            width: 641,
            height: 361,
        })
        .unwrap();
        assert_eq!(rounded.width, 640);
        assert_eq!(rounded.height, 360);
        // A origem não se move: o vídeo mostra a região escolhida, não uma
        // vizinha deslocada.
        assert_eq!((rounded.x, rounded.y), (10, 20));
    }

    #[test]
    fn the_minimum_selection_is_already_even_so_it_survives_the_rounding() {
        let rounded = even_region(PhysicalRect {
            x: 0,
            y: 0,
            width: MIN_SELECTION_EDGE,
            height: MIN_SELECTION_EDGE,
        })
        .unwrap();
        assert_eq!(rounded.width, MIN_SELECTION_EDGE);
        assert_eq!(rounded.height, MIN_SELECTION_EDGE);
    }

    #[test]
    fn a_region_that_rounds_below_the_minimum_is_refused_instead_of_recorded() {
        let error = even_region(PhysicalRect {
            x: 0,
            y: 0,
            width: MIN_SELECTION_EDGE - 1,
            height: MIN_SELECTION_EDGE,
        })
        .unwrap_err();
        assert_eq!(error.code, "invalid_selection");
    }

    #[test]
    fn neutral_pixels_stay_neutral_through_the_chroma_math() {
        let mut nv12 = Vec::new();
        bgra_to_nv12(&solid(2, 2, [128, 128, 128, 255]), &mut nv12).unwrap();
        assert_eq!(nv12.len(), 6);
        for chroma in &nv12[4..] {
            assert_eq!(*chroma, 128, "cinza não pode ganhar cor");
        }
    }

    #[test]
    fn white_and_black_land_on_the_limited_range_endpoints() {
        let mut white = Vec::new();
        bgra_to_nv12(&solid(2, 2, [255, 255, 255, 255]), &mut white).unwrap();
        assert_eq!(&white[..4], &[235, 235, 235, 235]);

        let mut black = Vec::new();
        bgra_to_nv12(&solid(2, 2, [0, 0, 0, 255]), &mut black).unwrap();
        assert_eq!(&black[..4], &[16, 16, 16, 16]);
    }

    /// O buffer é reaproveitado entre frames; um frame menor não pode deixar
    /// cauda do anterior colada no fim do plano.
    #[test]
    fn reusing_the_output_buffer_never_leaves_a_tail_from_the_previous_frame() {
        let mut nv12 = vec![0xAB; 4_096];
        bgra_to_nv12(&solid(2, 2, [0, 0, 0, 255]), &mut nv12).unwrap();
        assert_eq!(nv12.len(), 6);
    }

    #[test]
    fn an_odd_frame_is_refused_because_nv12_has_no_half_block() {
        let mut nv12 = Vec::new();
        let error = bgra_to_nv12(&solid(3, 2, [0, 0, 0, 255]), &mut nv12).unwrap_err();
        assert_eq!(error.code, "capture_unavailable");
    }

    #[test]
    fn an_unrotated_crop_copies_exactly_the_requested_rectangle() {
        // Pitch maior que a linha útil: o driver quase sempre entrega assim.
        let source = gradient_texture(16, 8, 16 * 4 + 32);
        let crop = crop_rotate_bgra(
            &source,
            16,
            8,
            16 * 4 + 32,
            DisplayRotation::Identity,
            PhysicalRect {
                x: 4,
                y: 2,
                width: 6,
                height: 4,
            },
        )
        .unwrap();
        assert_eq!((crop.width, crop.height), (6, 4));
        assert_eq!(&crop.pixels[..4], &[4, 2, 7, 255]);
        let last = crop.pixels.len() - 4;
        assert_eq!(&crop.pixels[last..], &[9, 5, 7, 255]);
    }

    /// Num monitor em pé a região vem do desktop girado, não do painel: ler o
    /// mesmo retângulo direto da textura devolveria outro pedaço da tela.
    #[test]
    fn a_rotated_display_is_read_through_the_inverse_mapping() {
        let source = gradient_texture(16, 8, 16 * 4);
        let crop = crop_rotate_bgra(
            &source,
            16,
            8,
            16 * 4,
            DisplayRotation::Rotate90,
            PhysicalRect {
                x: 0,
                y: 0,
                width: 2,
                height: 2,
            },
        )
        .unwrap();
        // Desktop (0,0) em 90° é o canto inferior esquerdo do painel: x=0, y=7.
        assert_eq!(&crop.pixels[..4], &[0, 7, 7, 255]);
        // Desktop (1,0) sobe uma linha do painel.
        assert_eq!(&crop.pixels[4..8], &[0, 6, 7, 255]);
        // Desktop (0,1) anda uma coluna do painel.
        assert_eq!(&crop.pixels[8..12], &[1, 7, 7, 255]);
    }

    #[test]
    fn a_rotated_display_swaps_the_desktop_axes() {
        assert_eq!(
            desktop_extent(1920, 1080, DisplayRotation::Identity),
            (1920, 1080)
        );
        assert_eq!(
            desktop_extent(1920, 1080, DisplayRotation::Rotate90),
            (1080, 1920)
        );
        assert_eq!(
            desktop_extent(1920, 1080, DisplayRotation::Rotate180),
            (1920, 1080)
        );
        assert_eq!(
            desktop_extent(1920, 1080, DisplayRotation::Rotate270),
            (1080, 1920)
        );
    }

    #[test]
    fn a_region_outside_the_rotated_desktop_is_reported_as_a_lost_target() {
        let source = gradient_texture(16, 8, 16 * 4);
        let error = crop_rotate_bgra(
            &source,
            16,
            8,
            16 * 4,
            DisplayRotation::Rotate90,
            PhysicalRect {
                x: 0,
                y: 0,
                width: 16,
                height: 2,
            },
        )
        .unwrap_err();
        assert_eq!(error.code, "target_lost");
    }
}
