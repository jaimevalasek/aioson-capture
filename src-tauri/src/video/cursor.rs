//! Composição do ponteiro do mouse sobre o frame gravado.
//!
//! RULE-video-recording-11: o ponteiro é sempre gravado. Nenhum backend de
//! captura do app compõe o cursor — a duplicação de desktop entrega a imagem sem
//! ele e a forma em separado, então o desenho é nosso.
//!
//! A duplicação só entrega a forma quando ela muda, então o estado abaixo é um
//! cache: entre duas trocas de cursor os frames reaproveitam a mesma forma.
//! Nada aqui depende do Windows, então cada regra de mistura é testável.

use super::frame::BgraFrame;

/// Formatos que a duplicação de desktop entrega.
///
/// `Monochrome` é o cursor de texto que aparece no terminal e no editor: dois
/// bitmaps de 1 bit empilhados, o de cima escolhendo o que fica transparente e o
/// de baixo o que fica preto, branco ou invertido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorShapeKind {
    Monochrome,
    Color,
    MaskedColor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CursorShape {
    pub kind: CursorShapeKind,
    pub width: u32,
    /// Altura visível. No monocromático já vem sem a máscara AND, que ocupa a
    /// metade de cima do buffer entregue pelo driver.
    pub height: u32,
    pub pitch: usize,
    pub pixels: Vec<u8>,
}

impl CursorShape {
    /// Recebe a forma como o driver a entrega e valida que o buffer comporta as
    /// duas máscaras do monocromático ou as linhas BGRA dos demais.
    pub fn new(
        kind: CursorShapeKind,
        width: u32,
        reported_height: u32,
        pitch: usize,
        pixels: Vec<u8>,
    ) -> Option<Self> {
        let height = if kind == CursorShapeKind::Monochrome {
            reported_height / 2
        } else {
            reported_height
        };
        if width == 0 || height == 0 || pitch == 0 {
            return None;
        }
        let minimum_pitch = match kind {
            CursorShapeKind::Monochrome => usize::try_from(width.div_ceil(8)).ok()?,
            CursorShapeKind::Color | CursorShapeKind::MaskedColor => {
                usize::try_from(width).ok()?.checked_mul(4)?
            }
        };
        let rows = if kind == CursorShapeKind::Monochrome {
            usize::try_from(height).ok()?.checked_mul(2)?
        } else {
            usize::try_from(height).ok()?
        };
        if pitch < minimum_pitch || pixels.len() < pitch.checked_mul(rows)? {
            return None;
        }
        Some(Self {
            kind,
            width,
            height,
            pitch,
            pixels,
        })
    }
}

/// Onde o ponteiro está e como ele se desenha agora.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CursorState {
    pub shape: Option<CursorShape>,
    /// Posição do canto superior esquerdo da forma, em coordenadas do desktop
    /// locais ao display. É o que a duplicação entrega: o hotspot já está
    /// aplicado e subtraí-lo de novo deslocaria o ponteiro.
    pub x: i32,
    pub y: i32,
    pub visible: bool,
}

fn mask_bit(pixels: &[u8], pitch: usize, row: usize, column: usize) -> bool {
    let index = row * pitch + column / 8;
    let Some(byte) = pixels.get(index) else {
        return false;
    };
    (byte >> (7 - (column % 8))) & 1 == 1
}

/// Desenha o ponteiro no frame já recortado.
///
/// `origin_x` / `origin_y` são o canto da região em coordenadas do desktop
/// locais ao display, os mesmos eixos da posição do cursor. O ponteiro pode
/// estar parcialmente fora da região: só a parte que cai dentro é desenhada.
pub fn composite_cursor(frame: &mut BgraFrame, origin_x: i32, origin_y: i32, state: &CursorState) {
    if !state.visible {
        return;
    }
    let Some(shape) = state.shape.as_ref() else {
        return;
    };
    let frame_width = i64::from(frame.width);
    let frame_height = i64::from(frame.height);
    let left = i64::from(state.x) - i64::from(origin_x);
    let top = i64::from(state.y) - i64::from(origin_y);

    for row in 0..usize::try_from(shape.height).unwrap_or(0) {
        let destination_y = top + row as i64;
        if destination_y < 0 || destination_y >= frame_height {
            continue;
        }
        let destination_row = destination_y as usize * usize::try_from(frame.width).unwrap_or(0) * 4;
        for column in 0..usize::try_from(shape.width).unwrap_or(0) {
            let destination_x = left + column as i64;
            if destination_x < 0 || destination_x >= frame_width {
                continue;
            }
            let destination = destination_row + destination_x as usize * 4;
            match shape.kind {
                CursorShapeKind::Monochrome => {
                    let visible_height = usize::try_from(shape.height).unwrap_or(0);
                    let transparent = mask_bit(&shape.pixels, shape.pitch, row, column);
                    let inverted =
                        mask_bit(&shape.pixels, shape.pitch, row + visible_height, column);
                    match (transparent, inverted) {
                        // AND 1 / XOR 0: a tela passa intacta.
                        (true, false) => {}
                        // AND 1 / XOR 1: inverte o que está embaixo. É assim que
                        // o cursor de texto continua visível sobre fundo claro e
                        // sobre fundo escuro.
                        (true, true) => {
                            for channel in 0..3 {
                                frame.pixels[destination + channel] =
                                    !frame.pixels[destination + channel];
                            }
                        }
                        (false, false) => {
                            frame.pixels[destination] = 0;
                            frame.pixels[destination + 1] = 0;
                            frame.pixels[destination + 2] = 0;
                        }
                        (false, true) => {
                            frame.pixels[destination] = 255;
                            frame.pixels[destination + 1] = 255;
                            frame.pixels[destination + 2] = 255;
                        }
                    }
                }
                CursorShapeKind::Color => {
                    let source = row * shape.pitch + column * 4;
                    let alpha = u32::from(shape.pixels[source + 3]);
                    if alpha == 0 {
                        continue;
                    }
                    for channel in 0..3 {
                        let over = u32::from(shape.pixels[source + channel]);
                        let under = u32::from(frame.pixels[destination + channel]);
                        let blended = (over * alpha + under * (255 - alpha) + 127) / 255;
                        frame.pixels[destination + channel] = blended.min(255) as u8;
                    }
                }
                CursorShapeKind::MaskedColor => {
                    let source = row * shape.pitch + column * 4;
                    // Aqui o canal alfa é máscara, não transparência: 0 troca o
                    // pixel, 0xFF o inverte contra a tela.
                    if shape.pixels[source + 3] == 0 {
                        for channel in 0..3 {
                            frame.pixels[destination + channel] = shape.pixels[source + channel];
                        }
                    } else {
                        for channel in 0..3 {
                            frame.pixels[destination + channel] ^= shape.pixels[source + channel];
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(width: u32, height: u32, pixel: [u8; 4]) -> BgraFrame {
        BgraFrame {
            pixels: pixel.repeat(usize::try_from(width * height).unwrap()),
            width,
            height,
        }
    }

    fn color_arrow() -> CursorShape {
        // 2x2 opaco no canto superior esquerdo, transparente no resto.
        let pixels = vec![
            10, 20, 30, 255, 0, 0, 0, 0, //
            0, 0, 0, 0, 40, 50, 60, 128, //
        ];
        CursorShape::new(CursorShapeKind::Color, 2, 2, 8, pixels).unwrap()
    }

    #[test]
    fn a_hidden_pointer_leaves_the_frame_untouched() {
        let mut target = frame(4, 4, [0, 0, 0, 255]);
        let untouched = target.clone();
        composite_cursor(
            &mut target,
            0,
            0,
            &CursorState {
                shape: Some(color_arrow()),
                x: 1,
                y: 1,
                visible: false,
            },
        );
        assert_eq!(target, untouched);
    }

    #[test]
    fn a_color_pointer_lands_where_the_duplication_reported_it() {
        let mut target = frame(4, 4, [0, 0, 0, 255]);
        composite_cursor(
            &mut target,
            0,
            0,
            &CursorState {
                shape: Some(color_arrow()),
                x: 1,
                y: 2,
                visible: true,
            },
        );
        let pixel = (2 * 4 + 1) * 4;
        assert_eq!(&target.pixels[pixel..pixel + 3], &[10, 20, 30]);
        // Alfa zero não pinta nada.
        let transparent = (2 * 4 + 2) * 4;
        assert_eq!(&target.pixels[transparent..transparent + 3], &[0, 0, 0]);
        // Meio alfa mistura com o fundo preto.
        let blended = (3 * 4 + 2) * 4;
        assert_eq!(&target.pixels[blended..blended + 3], &[20, 25, 30]);
    }

    /// A posição do cursor é do desktop; a região quase nunca começa em (0,0).
    #[test]
    fn the_pointer_is_placed_relative_to_the_recorded_region() {
        let mut target = frame(4, 4, [0, 0, 0, 255]);
        composite_cursor(
            &mut target,
            100,
            50,
            &CursorState {
                shape: Some(color_arrow()),
                x: 101,
                y: 50,
                visible: true,
            },
        );
        let pixel = (0 * 4 + 1) * 4;
        assert_eq!(&target.pixels[pixel..pixel + 3], &[10, 20, 30]);
    }

    #[test]
    fn a_pointer_half_outside_the_region_draws_only_the_part_that_fits() {
        let mut target = frame(4, 4, [0, 0, 0, 255]);
        composite_cursor(
            &mut target,
            0,
            0,
            &CursorState {
                shape: Some(color_arrow()),
                x: -1,
                y: 3,
                visible: true,
            },
        );
        // A coluna 0 da forma cai fora à esquerda; a coluna 1, com alfa 128 na
        // segunda linha, cairia fora embaixo. Nada estoura o buffer.
        assert_eq!(target.pixels.len(), 4 * 4 * 4);
    }

    #[test]
    fn a_monochrome_pointer_inverts_instead_of_disappearing_on_matching_background() {
        // 8x1 visível: máscara AND toda 1 (transparente) e XOR toda 1 (inverte).
        let shape = CursorShape::new(
            CursorShapeKind::Monochrome,
            8,
            2,
            1,
            vec![0b1111_1111, 0b1111_1111],
        )
        .unwrap();
        let mut target = frame(8, 1, [10, 20, 30, 255]);
        composite_cursor(
            &mut target,
            0,
            0,
            &CursorState {
                shape: Some(shape),
                x: 0,
                y: 0,
                visible: true,
            },
        );
        assert_eq!(&target.pixels[..4], &[245, 235, 225, 255]);
    }

    #[test]
    fn a_monochrome_pointer_paints_black_and_white_where_the_masks_say_so() {
        // AND toda 0: opaco. XOR alterna, então metade preta e metade branca.
        let shape = CursorShape::new(
            CursorShapeKind::Monochrome,
            8,
            2,
            1,
            vec![0b0000_0000, 0b1111_0000],
        )
        .unwrap();
        let mut target = frame(8, 1, [10, 20, 30, 255]);
        composite_cursor(
            &mut target,
            0,
            0,
            &CursorState {
                shape: Some(shape),
                x: 0,
                y: 0,
                visible: true,
            },
        );
        assert_eq!(&target.pixels[..3], &[255, 255, 255]);
        assert_eq!(&target.pixels[16..19], &[0, 0, 0]);
    }

    #[test]
    fn a_masked_color_pointer_replaces_or_inverts_by_its_mask_byte() {
        let shape = CursorShape::new(
            CursorShapeKind::MaskedColor,
            2,
            1,
            8,
            vec![1, 2, 3, 0, 255, 255, 255, 255],
        )
        .unwrap();
        let mut target = frame(2, 1, [10, 20, 30, 255]);
        composite_cursor(
            &mut target,
            0,
            0,
            &CursorState {
                shape: Some(shape),
                x: 0,
                y: 0,
                visible: true,
            },
        );
        assert_eq!(&target.pixels[..3], &[1, 2, 3]);
        assert_eq!(&target.pixels[4..7], &[245, 235, 225]);
    }

    /// Um buffer menor que o prometido pelo cabeçalho viraria leitura fora do
    /// vetor no meio da gravação; a forma é recusada antes de entrar no cache.
    #[test]
    fn a_shape_shorter_than_its_own_header_is_refused() {
        assert!(CursorShape::new(CursorShapeKind::Color, 4, 4, 16, vec![0; 32]).is_none());
        assert!(CursorShape::new(CursorShapeKind::Monochrome, 8, 4, 1, vec![0; 3]).is_none());
        assert!(CursorShape::new(CursorShapeKind::Color, 0, 4, 16, vec![0; 64]).is_none());
    }
}
