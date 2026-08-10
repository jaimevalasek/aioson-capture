use super::geometry::RgbaFrame;

/// Grade da assinatura. 32×18 mantém a proporção usual de tela e dá células grandes o
/// bastante para que ruído de antialiasing não vire "mudança".
pub const SIGNATURE_COLUMNS: u32 = 32;
pub const SIGNATURE_ROWS: u32 = 18;

/// Diferença mínima de luminância (0-255) para considerar uma célula alterada.
const CELL_LUMA_DELTA: u8 = 8;

/// Quantas células precisam mudar para o frame contar como mudança. Uma célula isolada
/// é cursor piscando ou dígito de relógio; troca de janela, aba, diálogo ou scroll
/// altera dezenas.
const MIN_CHANGED_CELLS: usize = 2;

/// Amostra 1 pixel a cada 4 em cada eixo. Numa região 4K isso são ~520 mil leituras em
/// vez de 8,3 milhões por sondagem, e cada célula ainda recebe centenas de amostras —
/// a média por célula não muda de forma perceptível. Menos tempo aqui é menos espera
/// quando o usuário aperta Parar no meio de uma sondagem.
const SAMPLE_STRIDE: usize = 4;

/// Luminância média por célula do frame. É o suficiente para decidir se vale gravar um
/// PNG novo, e é barato o bastante para rodar a cada sondagem sem tocar o disco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameSignature {
    cells: Vec<u8>,
}

impl FrameSignature {
    pub fn from_frame(frame: &RgbaFrame) -> Self {
        let columns = SIGNATURE_COLUMNS as usize;
        let rows = SIGNATURE_ROWS as usize;
        let mut sums = vec![0u64; columns * rows];
        let mut counts = vec![0u64; columns * rows];

        for y in (0..frame.height as usize).step_by(SAMPLE_STRIDE) {
            let row = (y * rows) / frame.height.max(1) as usize;
            for x in (0..frame.width as usize).step_by(SAMPLE_STRIDE) {
                let column = (x * columns) / frame.width.max(1) as usize;
                let offset = (y * frame.width as usize + x) * 4;
                let Some(pixel) = frame.pixels.get(offset..offset + 3) else {
                    continue;
                };
                // Luma ITU-R BT.601: a percepção de mudança acompanha o brilho.
                let luma = (u64::from(pixel[0]) * 299
                    + u64::from(pixel[1]) * 587
                    + u64::from(pixel[2]) * 114)
                    / 1_000;
                let cell = row.min(rows - 1) * columns + column.min(columns - 1);
                sums[cell] += luma;
                counts[cell] += 1;
            }
        }

        let cells = sums
            .iter()
            .zip(counts.iter())
            .map(|(sum, count)| {
                if *count == 0 {
                    0
                } else {
                    u8::try_from(sum / count).unwrap_or(u8::MAX)
                }
            })
            .collect();
        Self { cells }
    }

    pub fn differs_from(&self, previous: &Self) -> bool {
        if self.cells.len() != previous.cells.len() {
            return true;
        }
        let changed = self
            .cells
            .iter()
            .zip(previous.cells.iter())
            .filter(|(current, earlier)| current.abs_diff(**earlier) >= CELL_LUMA_DELTA)
            .count();
        changed >= MIN_CHANGED_CELLS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(width: u32, height: u32, fill: u8) -> RgbaFrame {
        RgbaFrame {
            pixels: vec![fill; (width * height * 4) as usize],
            width,
            height,
        }
    }

    fn paint_cell(frame: &mut RgbaFrame, column: u32, row: u32, value: u8) {
        let cell_width = frame.width / SIGNATURE_COLUMNS;
        let cell_height = frame.height / SIGNATURE_ROWS;
        for y in row * cell_height..(row + 1) * cell_height {
            for x in column * cell_width..(column + 1) * cell_width {
                let offset = ((y * frame.width + x) * 4) as usize;
                for channel in 0..3 {
                    frame.pixels[offset + channel] = value;
                }
            }
        }
    }

    #[test]
    fn an_identical_screen_is_not_a_change() {
        let first = FrameSignature::from_frame(&frame(320, 180, 40));
        let second = FrameSignature::from_frame(&frame(320, 180, 40));
        assert!(!second.differs_from(&first));
    }

    #[test]
    fn a_single_cell_blinking_does_not_trigger_a_capture() {
        let base = frame(320, 180, 40);
        let mut blinking = base.clone();
        paint_cell(&mut blinking, 4, 9, 255);
        let previous = FrameSignature::from_frame(&base);
        assert!(!FrameSignature::from_frame(&blinking).differs_from(&previous));
    }

    #[test]
    fn a_real_content_change_triggers_a_capture() {
        let base = frame(320, 180, 40);
        let mut dialog = base.clone();
        for column in 10..20 {
            for row in 6..12 {
                paint_cell(&mut dialog, column, row, 220);
            }
        }
        let previous = FrameSignature::from_frame(&base);
        assert!(FrameSignature::from_frame(&dialog).differs_from(&previous));
    }

    #[test]
    fn a_resized_capture_counts_as_a_change() {
        let previous = FrameSignature::from_frame(&frame(320, 180, 40));
        let mut resized = FrameSignature::from_frame(&frame(320, 180, 40));
        resized.cells.truncate(10);
        assert!(resized.differs_from(&previous));
    }
}
