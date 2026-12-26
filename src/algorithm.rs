//! OpenCV BlockMeanHash mode 1 uses 16×16 windows with an 8-pixel stride.
use crate::Rgb;
use perceptual_core::pixels::hex;

const SIDE: usize = 256;
const TILE: usize = 8;
const GRID: usize = SIDE / TILE;
const WINDOWS: usize = GRID - 1;
const SCALE: u32 = (SIDE * SIDE / (4 * TILE * TILE)) as u32;
type Pixel = [u8; 3];
type Row = [Pixel; SIDE];
type Tiles = [[u16; GRID]; GRID];

pub fn hash(image: &Rgb<'_>) -> Vec<String> {
    let tiles = image_tiles(image);
    // Count each pixel once, even where four windows overlap. A window
    // sum is integral, so rounding the threshold up preserves exact ties.
    let total: u32 = tiles.as_flattened().iter().copied().map(u32::from).sum();
    let threshold = total.div_ceil(SCALE) as u16;
    let mut bytes = [0u8; (WINDOWS * WINDOWS).div_ceil(8)];
    for (y, rows) in tiles.windows(2).enumerate() {
        for x in 0..WINDOWS {
            // Four tiles sum to at most 16 * 16 * 255 = 65,280.
            let sum = rows[0][x] + rows[0][x + 1] + rows[1][x] + rows[1][x + 1];
            // Row boundaries are not byte-aligned. Only bit 0 of byte 120 is used.
            let bit = y * WINDOWS + x;
            bytes[bit / 8] |= u8::from(sum >= threshold) << (bit % 8);
        }
    }
    vec![hex(&bytes)]
}

fn image_tiles(image: &Rgb<'_>) -> Tiles {
    let (w, h) = (image.width, image.height);
    let pixels = image.pixels.as_chunks::<3>().0;
    match (w, h) {
        // With even integer scale factors, the four center pixels have equal weights.
        (512, 512 | 1024) => downscale::<2>(pixels, h),
        (1024, 512 | 1024) => downscale::<4>(pixels, h),
        (SIDE, SIDE) => {
            let rows = pixels.as_chunks::<SIDE>().0;
            tile_sums(|y, row| *row = rows[y])
        }
        _ => interpolate(pixels, w, h),
    }
}

// Keep one RGB row and the vertical sums for one band of tiles. OpenCV
// rounds each resized channel to a byte before converting it to grayscale.
fn tile_sums(mut resize: impl FnMut(usize, &mut Row)) -> Tiles {
    let mut row = [[0; 3]; SIDE];
    let mut tiles = [[0; GRID]; GRID];
    for (band, blocks) in tiles.iter_mut().enumerate() {
        let mut columns = [0u16; SIDE];
        for y in band * TILE..(band + 1) * TILE {
            resize(y, &mut row);
            for (sum, &[r, g, b]) in columns.iter_mut().zip(&row) {
                let luma = 9798 * u32::from(r) + 19235 * u32::from(g) + 3735 * u32::from(b);
                *sum += ((luma + 16384) >> 15) as u16;
            }
        }
        for (dst, group) in blocks.iter_mut().zip(columns.chunks_exact(TILE)) {
            *dst = group.iter().sum();
        }
    }
    tiles
}

fn downscale<const STEP: usize>(pixels: &[Pixel], height: usize) -> Tiles {
    let width = SIDE * STEP;
    let dy = height / SIDE;
    // Vertical addition is contiguous over all three channels. Keep the
    // intermediate sums unrounded until the two columns are combined.
    let mut vertical = [[0u16; 3]; 1024];
    tile_sums(|y, out| {
        let start = (y * dy + dy / 2 - 1) * width;
        let (top, bottom) = pixels[start..start + 2 * width].split_at(width);
        let sums = &mut vertical[..width];
        for ((dst, &a), &b) in sums
            .as_flattened_mut()
            .iter_mut()
            .zip(top.as_flattened())
            .zip(bottom.as_flattened())
        {
            *dst = u16::from(a) + u16::from(b);
        }
        for (dst, group) in out.iter_mut().zip(sums.as_chunks::<STEP>().0) {
            let x = STEP / 2;
            *dst = std::array::from_fn(|c| ((group[x - 1][c] + group[x][c] + 2) >> 2) as u8);
        }
    })
}

// Match the reciprocal and tie rounding of OpenCV’s exact linear resize.
fn taps(n: usize) -> [(usize, usize, u16); SIDE] {
    let scale = 1.0 / (SIDE as f64 / n as f64);
    std::array::from_fn(|i| {
        let x = ((i as f64 + 0.5) * scale - 0.5).clamp(0., n as f64 - 1.);
        let weight = (x.fract() * 256.).round_ties_even() as u16;
        (x as usize, (x as usize + 1).min(n - 1), weight)
    })
}

fn interpolate(pixels: &[Pixel], width: usize, height: usize) -> Tiles {
    let xs = taps(width);
    let ys = taps(height);
    let mut cache = [[[0u16; 3]; SIDE]; 2];
    let mut keys = [usize::MAX; 2];
    tile_sums(|y, out| {
        let (y0, y1, fy) = ys[y];
        // Consecutive rows always occupy different slots. At a clamped
        // border the same row can supply both samples.
        for index in [y0, y1] {
            let slot = index % 2;
            if keys[slot] == index {
                continue;
            }
            let row = &pixels[index * width..][..width];
            for (dst, &(i, j, fx)) in cache[slot].iter_mut().zip(&xs) {
                // The horizontal weights add to 256, so 255 * 256 fits in u16.
                *dst = std::array::from_fn(|c| {
                    u16::from(row[i][c]) * (256 - fx) + u16::from(row[j][c]) * fx
                });
            }
            keys[slot] = index;
        }
        let top = cache[y0 % 2].as_flattened();
        let bottom = cache[y1 % 2].as_flattened();
        let t = u32::from(fy);
        for (i, v) in out.as_flattened_mut().iter_mut().enumerate() {
            let value = u32::from(top[i]) * (256 - t) + u32::from(bottom[i]) * t;
            *v = ((value + 32768) >> 16) as u8;
        }
    })
}

#[test]
fn overlapping_windows_pack_across_rows_and_end_with_one_bit() {
    // Each white 8×8 tile lights four windows on the 31×31 grid. Moving
    // the last tile left flips the 961st bit while byte 119 stays nonzero.
    for (last_x, suffix) in [(240, "000300008001"), (232, "80010000c000")] {
        let mut pixels = vec![0; 256 * 256 * 3];
        for (x, y) in [(8, 8), (56, 24), (last_x, 240)] {
            for row in y..y + 8 {
                let start = (row * 256 + x) * 3;
                pixels[start..start + 8 * 3].fill(255);
            }
        }
        let image = Rgb {
            width: 256,
            height: 256,
            pixels: &pixels,
        };
        let expected = format!("03000080010000003000000018{}{suffix}", "00".repeat(102));
        assert_eq!(hash(&image), [expected]);
    }
}

#[test]
fn counts_pixels_once_for_the_global_mean() {
    let mut pixels = vec![128; SIDE * SIDE * 3];
    // Equal changes cancel in the image mean. The corner belongs to one
    // window, the interior pixel to four. Only the first window is below it.
    pixels[..3].fill(127);
    let i = (32 * SIDE + 32) * 3;
    pixels[i..i + 3].fill(129);
    let image = Rgb {
        width: SIDE,
        height: SIDE,
        pixels: &pixels,
    };
    assert_eq!(hash(&image), [format!("fe{}01", "ff".repeat(119))]);
}

#[test]
fn all_white_keeps_ties_and_zero_padding() {
    let pixels = vec![255; SIDE * SIDE * 3];
    let image = Rgb {
        width: SIDE,
        height: SIDE,
        pixels: &pixels,
    };
    assert_eq!(hash(&image), [format!("{}01", "ff".repeat(120))]);
}

#[cfg(test)]
fn pattern(width: usize, height: usize) -> Vec<u8> {
    (0..height)
        .flat_map(|y| {
            (0..width).flat_map(move |x| {
                [
                    (13 * x + 7 * y) as u8,
                    ((5 * x) ^ (17 * y)) as u8,
                    (x * y + 19 * y) as u8,
                ]
            })
        })
        .collect()
}

#[test]
fn matches_opencv_mode_one_at_half_size() {
    let image = Rgb {
        width: 512,
        height: 512,
        pixels: &pattern(512, 512),
    };
    assert_eq!(
        hash(&image),
        [concat!(
            "203c203cc718c7588e638ec339c33993739c737cc778c7708e738ec738c738",
            "8c338cb338c73887f18ef12ee739e7799c739ceb39ef399f339e3318421842",
            "203c203cc718c7588e638ec339c33993739c737cc778c7708e738ec738c738",
            "8c338cb338c73887f18ef12ee739e7799c739ceb39ef399f339e3300"
        )]
    );
}

#[test]
fn matches_full_grayscale_tile_sums() {
    // Compare the sums before thresholding. A one-byte rounding difference
    // might be invisible in the final hash.
    for (w, h) in [
        (1, 1),
        (1, 17),
        (49, 93),
        (64, 64),
        (253, 257),
        (256, 256),
        (737, 251),
        (511, 511),
        (511, 512),
        (640, 640),
        (1023, 1024),
        (640, 480),
        (512, 512),
        (512, 1024),
        (1024, 512),
        (1024, 1024),
    ] {
        let image = Rgb {
            width: w,
            height: h,
            pixels: &pattern(w, h),
        };
        let actual = image_tiles(&image);
        let gray = perceptual_core::pixels::cv_gray(&image, SIDE, SIDE);
        let mut expected = [[0u16; GRID]; GRID];
        for (y, row) in gray.chunks_exact(SIDE).enumerate() {
            for (x, &value) in row.iter().enumerate() {
                expected[y / TILE][x / TILE] += u16::from(value);
            }
        }
        assert_eq!(actual, expected, "{w}×{h}");
        assert_eq!(
            hash(&image),
            [perceptual_core::pixels::block_means(&image, true)]
        );
    }
}

#[test]
fn rounds_each_channel_before_luma_at_even_scales() {
    for (w, h) in [(512, 512), (1024, 1024), (1024, 512), (512, 1024)] {
        let mut rgb = vec![128; w * h * 3];
        // One extra unit of green rounds down. Two round up, raising
        // the luma by one only if interpolation precedes conversion.
        let i = 3 * ((h / SIDE / 2) * w + w / SIDE / 2) + 1;
        rgb[i] = 129;
        assert_eq!(
            hash(&Rgb {
                width: w,
                height: h,
                pixels: &rgb
            }),
            [format!("{}01", "ff".repeat(120))]
        );
        rgb[i] = 130;
        assert_eq!(
            hash(&Rgb {
                width: w,
                height: h,
                pixels: &rgb
            }),
            [format!("01{}", "00".repeat(120))]
        );
    }
}
