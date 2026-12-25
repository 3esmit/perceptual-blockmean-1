//! OpenCV BlockMeanHash mode 1 uses 16×16 windows with an 8-pixel stride.

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    vec![perceptual_core::pixels::block_means(image, true)]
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
        let image = crate::Rgb {
            width: 256,
            height: 256,
            pixels: &pixels,
        };
        let expected = format!("03000080010000003000000018{}{suffix}", "00".repeat(102));
        assert_eq!(hash(&image), [expected]);
    }
}
