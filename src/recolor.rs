use palette::convert::FromColorUnclamped;
use palette::{FromColor, LinSrgb, Oklab, Srgb};
use rayon::prelude::*;

const STEPS: usize = 32;
const AXIS: usize = STEPS + 1;
const PLANE: usize = AXIS * AXIS;
const CHUNK_PIXELS: usize = 32_768;

pub struct ColorMap {
    grid: Vec<[f32; 3]>,
}

impl ColorMap {
    pub fn new(colors: &[[u8; 3]]) -> Self {
        let colors: Vec<Oklab> = colors
            .iter()
            .map(|&[r, g, b]| Oklab::from_color(Srgb::new(r, g, b).into_linear::<f32>()))
            .collect();
        let min_l = colors.iter().map(|color| color.l).fold(1.0, f32::min);
        let max_l = colors.iter().map(|color| color.l).fold(0.0, f32::max);
        let mut grid = Vec::with_capacity(AXIS * PLANE);

        for r in 0..AXIS {
            for g in 0..AXIS {
                for b in 0..AXIS {
                    let [r, g, b] = [r, g, b].map(|value| value as f32 / STEPS as f32);
                    let original = Oklab::from_color(Srgb::new(r, g, b).into_linear::<f32>());
                    let target = recolor(original, &colors, min_l, max_l);
                    let rgb: Srgb = Srgb::from_linear(in_gamut(target));
                    grid.push([rgb.red, rgb.green, rgb.blue]);
                }
            }
        }
        Self { grid }
    }

    pub fn apply_u8(&self, pixels: &mut [u8], channels: usize) {
        self.apply(pixels, channels, 255.0, |value| value.round() as u8);
    }

    pub fn apply_u16(&self, pixels: &mut [u16], channels: usize) {
        self.apply(pixels, channels, 65535.0, |value| value.round() as u16);
    }

    fn apply<T: Copy + Into<f32> + Send>(
        &self,
        pixels: &mut [T],
        channels: usize,
        max: f32,
        quantize: impl Fn(f32) -> T + Sync,
    ) {
        let recolor_chunk = |chunk: &mut [T]| {
            for pixel in chunk.chunks_exact_mut(channels) {
                let output = self.sample([
                    pixel[0].into() / max,
                    pixel[1].into() / max,
                    pixel[2].into() / max,
                ]);
                for (channel, value) in pixel.iter_mut().zip(output) {
                    *channel = quantize(value * max);
                }
            }
        };

        let chunk_size = CHUNK_PIXELS * channels;
        if pixels.len() > chunk_size {
            pixels.par_chunks_mut(chunk_size).for_each(recolor_chunk);
        } else {
            recolor_chunk(pixels);
        }
    }

    fn sample(&self, rgb: [f32; 3]) -> [f32; 3] {
        let [(r, r_fraction), (g, g_fraction), (b, b_fraction)] = rgb.map(grid_coordinate);
        let base = r * PLANE + g * AXIS + b;
        let along_b = |offset| mix_rgb(self.grid[offset], self.grid[offset + 1], b_fraction);
        let along_g = |offset| mix_rgb(along_b(offset), along_b(offset + AXIS), g_fraction);
        mix_rgb(along_g(base), along_g(base + PLANE), r_fraction)
    }
}

fn grid_coordinate(component: f32) -> (usize, f32) {
    let position = component * STEPS as f32;
    let index = (position as usize).min(STEPS - 1);
    (index, position - index as f32)
}

fn mix_rgb(left: [f32; 3], right: [f32; 3], fraction: f32) -> [f32; 3] {
    std::array::from_fn(|channel| mix(left[channel], right[channel], fraction))
}

fn mix(left: f32, right: f32, amount: f32) -> f32 {
    left + (right - left) * amount
}

fn recolor(original: Oklab, colors: &[Oklab], min_l: f32, max_l: f32) -> Oklab {
    let (mut total, mut a, mut b) = (0.0, 0.0, 0.0);
    for &color in colors {
        let d_l = original.l - color.l;
        let d_a = original.a - color.a;
        let d_b = original.b - color.b;
        let distance_squared = d_l * d_l + d_a * d_a + d_b * d_b;
        let denominator = 0.01 + distance_squared;
        let weight = 1.0 / (denominator * denominator);
        total += weight;
        a += color.a * weight;
        b += color.b * weight;
    }
    Oklab::new(
        mix(original.l, mix(min_l, max_l, original.l), 0.25),
        mix(original.a, a / total, 0.65),
        mix(original.b, b / total, 0.65),
    )
}

fn in_gamut(color: Oklab) -> LinSrgb {
    let convert = |chroma| {
        LinSrgb::from_color_unclamped(Oklab::new(color.l, color.a * chroma, color.b * chroma))
    };
    let rgb = convert(1.0);
    if is_in_gamut(rgb) {
        return rgb;
    }

    // Reduce chroma along a constant-lightness, constant-hue ray.
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..16 {
        let middle = (low + high) * 0.5;
        if is_in_gamut(convert(middle)) {
            low = middle;
        } else {
            high = middle;
        }
    }
    convert(low)
}

fn is_in_gamut(rgb: LinSrgb) -> bool {
    [rgb.red, rgb.green, rgb.blue]
        .iter()
        .all(|channel| (0.0..=1.0).contains(channel))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::themes::Theme;

    #[test]
    fn gray_ramp_preserves_lightness_order_and_has_intermediate_colors() {
        for theme in <Theme as clap::ValueEnum>::value_variants() {
            let map = ColorMap::new(&theme.colors());
            let ramp: Vec<_> = (0..=255)
                .map(|value| map.sample([value as f32 / 255.0; 3]))
                .collect();
            let lightness = |&[r, g, b]: &[f32; 3]| {
                Oklab::from_color(Srgb::new(r, g, b).into_linear::<f32>()).l
            };
            assert!(
                ramp.windows(2)
                    .all(|pair| lightness(&pair[0]) < lightness(&pair[1]))
            );
            assert!(ramp.iter().any(|rgb| rgb[0] != rgb[1]));
        }
    }

    #[test]
    fn interpolation_covers_white_and_preserves_alpha_when_parallel() {
        let map = ColorMap::new(&Theme::Dracula.colors());
        assert_eq!(map.sample([1.0; 3]), map.grid[AXIS * PLANE - 1]);
        let mut pixels = [255, 30, 0, 87].repeat(CHUNK_PIXELS + 7);
        let mut one_pixel = [255, 30, 0, 87];
        map.apply_u8(&mut one_pixel, 4);
        map.apply_u8(&mut pixels, 4);
        assert_ne!(one_pixel, [255, 30, 0, 87]);
        assert_eq!(one_pixel[3], 87);
        assert!(
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| *pixel == one_pixel)
        );
    }
}
