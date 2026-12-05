//! The procedural pictures of the gate, built with the same formulas as `gate.cpp`.

use image::{GrayImage, ImageBuffer, Luma, Pixel, RgbImage, RgbaImage};

/// The pictures of one size class.
pub struct Pictures {
    pub gray: GrayImage,
    /// `gray` rolled 7 px right and 3 px down (the phase correlation pair).
    pub shifted: GrayImage,
    /// A 32x32 crop of `gray` at a third of its size (template matching).
    pub template: GrayImage,
    pub rgb: RgbImage,
    pub rgba: RgbaImage,
    pub blobs: GrayImage,
}

/// 32-bit LCG noise (`s = s * 1664525 + 1013904223`, byte `s >> 24`), row-major.
fn noise<P: Pixel<Subpixel = u8>>(w: u32, h: u32, seed: u32) -> ImageBuffer<P, Vec<u8>> {
    let mut s = seed;
    let raw = (0..w as usize * h as usize * usize::from(P::CHANNEL_COUNT))
        .map(|_| {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (s >> 24) as u8
        })
        .collect();
    ImageBuffer::from_raw(w, h, raw).expect("buffer of the right length")
}

/// 30x30 squares on a 40 px grid, with a 10x10 hole where `(x/40 + y/40)` is even.
fn blobs(w: u32, h: u32) -> GrayImage {
    GrayImage::from_fn(w, h, |x, y| {
        let (cx, cy) = (x % 40, y % 40);
        let hole = (x / 40 + y / 40) % 2 == 0 && (10..20).contains(&cx) && (10..20).contains(&cy);
        Luma([if cx < 30 && cy < 30 && !hole { 255 } else { 0 }])
    })
}

pub fn pictures(w: u32, h: u32) -> Pictures {
    let gray: GrayImage = noise(w, h, 1);
    let shifted = GrayImage::from_fn(w, h, |x, y| {
        *gray.get_pixel((x + w - 7) % w, (y + h - 3) % h)
    });
    let template = GrayImage::from_fn(32, 32, |x, y| *gray.get_pixel(w / 3 + x, h / 3 + y));
    Pictures {
        shifted,
        template,
        rgb: noise(w, h, 2),
        rgba: noise(w, h, 3),
        blobs: blobs(w, h),
        gray,
    }
}

/// Four corners, clockwise from the top left.
pub type Corners = [(f32, f32); 4];

/// The page rectangle and the skewed quadrilateral of the perspective probes.
pub fn page_and_quad(w: u32, h: u32) -> (Corners, Corners) {
    let (w, h) = (w as f32 - 1.0, h as f32 - 1.0);
    (
        [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)],
        [
            (0.05 * w, 0.02 * h),
            (0.97 * w, 0.0),
            (w, 0.98 * h),
            (0.0, h),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blobs_have_holes_and_gaps() {
        let m = blobs(80, 40);
        assert_eq!(m.get_pixel(0, 0).0[0], 255);
        assert_eq!(m.get_pixel(15, 15).0[0], 0);
        assert_eq!(m.get_pixel(35, 5).0[0], 0);
        assert_eq!(m.get_pixel(55, 15).0[0], 255);
    }

    #[test]
    fn noise_follows_the_lcg_and_the_shift_rolls() {
        let p = pictures(64, 48);
        let s = 1u32.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        assert_eq!(p.gray.as_raw()[0], (s >> 24) as u8);
        assert_eq!(p.shifted.get_pixel(7, 3), p.gray.get_pixel(0, 0));
    }
}
