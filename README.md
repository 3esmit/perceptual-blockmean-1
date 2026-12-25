# perceptual-blockmean-1

OpenCV-style BlockMeanHash mode 1 in Rust using overlapping image blocks.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-blockmean-1.git perceptual-blockmean-1
```

```rust
use perceptual_blockmean_1::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_blockmean_1::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 242-digit hexadecimal string. Compare the 961 window bits by Hamming distance. Only the low bit of the final byte carries data.

A 16×16 window advances eight pixels at a time across a 256×256 grayscale image. Each window sets a bit when its mean reaches or exceeds the image mean. Bits run across row boundaries, least significant bit first.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/opencv/opencv_contrib/tree/4.x/modules/img_hash/src>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
