use std::sync::Arc;

/// Reduces one-texel color noise in low-bit-depth backdrop art before scaling.
/// Alpha is preserved, and nearby colors contribute less across large color
/// or alpha differences.
pub fn soften_dither_bgra(width: u32, height: u32, pixels: &Arc<[u8]>) -> Arc<[u8]> {
    let width = width as usize;
    let height = height as usize;
    let Ok(source) = bytemuck::try_cast_slice::<u8, [u8; 4]>(pixels) else {
        return Arc::clone(pixels);
    };
    if width == 0 || height == 0 || width.checked_mul(height) != Some(source.len()) {
        return Arc::clone(pixels);
    }

    // A step in a 4-bit color channel expands to 17 in the decoded BGRA.
    const PALETTE_STEP: u32 = 17;
    const CENTER_WEIGHT: u32 = 4 * PALETTE_STEP;
    let mut output = None;
    for y in 0..height {
        let rows = [y.saturating_sub(1), y, (y + 1).min(height - 1)];
        for x in 0..width {
            let index = y * width + x;
            let center = source[index];
            if center[3] == 0 {
                continue;
            }
            let columns = [x.saturating_sub(1), x, (x + 1).min(width - 1)];
            let mut sum = center.map(|channel| u32::from(channel) * CENTER_WEIGHT);
            let mut total = CENTER_WEIGHT;
            for (dy, row) in rows.into_iter().enumerate() {
                for (dx, column) in columns.into_iter().enumerate() {
                    if dx == 1 && dy == 1 {
                        continue;
                    }
                    let neighbor = source[row * width + column];
                    if neighbor[3] == 0 {
                        continue;
                    }
                    let distance = center[0]
                        .abs_diff(neighbor[0])
                        .max(center[1].abs_diff(neighbor[1]))
                        .max(center[2].abs_diff(neighbor[2]))
                        .max(center[3].abs_diff(neighbor[3]));
                    let similarity = (2 * PALETTE_STEP)
                        .saturating_sub(u32::from(distance))
                        .min(PALETTE_STEP);
                    // The 3x3 kernel gives axial neighbors twice the weight of diagonals.
                    let weight = if dx == 1 || dy == 1 {
                        2 * similarity
                    } else {
                        similarity
                    };
                    total += weight;
                    for channel in 0..3 {
                        sum[channel] += u32::from(neighbor[channel]) * weight;
                    }
                }
            }
            let color = sum.map(|value| ((value + total / 2) / total) as u8);
            if color[..3] != center[..3] {
                let output = output.get_or_insert_with(|| pixels.to_vec());
                output[index * 4..index * 4 + 3].copy_from_slice(&color[..3]);
            }
        }
    }
    output.map_or_else(|| Arc::clone(pixels), Arc::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blends_a_palette_step_and_preserves_color_and_alpha_edges() {
        let mut pixels = Vec::new();
        for y in 0..3 {
            for x in 0..6 {
                let value = match x {
                    4 => 34,
                    5 => 51,
                    _ => 102 + ((x + y) % 2) as u8 * 17,
                };
                pixels.extend_from_slice(&[value, value, value, if x == 5 { 0 } else { 255 }]);
            }
        }
        let pixels = Arc::from(pixels);
        let softened = soften_dither_bgra(6, 3, &pixels);
        assert_eq!(&softened[28..36], &[111, 111, 111, 255, 111, 111, 111, 255]);
        for row in 0..3 {
            assert_eq!(
                &softened[row * 24 + 16..row * 24 + 24],
                &pixels[row * 24 + 16..row * 24 + 24]
            );
        }
    }
}
