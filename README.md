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

## Implementation notes

The previous implementation resized the input, stored a full 256×256 grayscale image and then summed its 8×8 tiles. This version uses the row processing from mode 0. It converts one RGB row at a time to grayscale and accumulates column sums over eight rows. Each group of eight columns produces one tile sum. Temporary rows and sums live on the stack.

Mode 1 keeps a 32×32 grid of tile sums. Each group of four adjacent tiles forms a 16×16 window. An interior tile contributes to four windows but only once to the image mean. Summing the overlapping windows to compute that mean would give extra weight to interior pixels.

- At 256×256 the algorithm reads the original rows directly.
- When each axis shrinks by a factor of two or four, the four central samples have equal weights. Rust adds their values per channel and rounds once with `(sum + 2) >> 2`.
- For other sizes, Rust computes the same fixed-point interpolation weights as OpenCV, preserving the reciprocal scale and ties-to-even rounding. It caches two horizontally interpolated rows and delays rounding to RGB8 until after vertical interpolation.

Each channel is rounded before grayscale conversion. The threshold is `ceil(image_sum / 256)` because a window covers 1/256 of the image. Comparing each integer window sum against that threshold is equivalent to `window_sum * 256 >= image_sum`, including ties. A tile sums to at most 16,320 and a window to at most 65,280. Both fit in `u16`. The full image sum uses `u32`.

The implementation packs all 31×31 decisions into a fixed 121-byte buffer. Bit `31*y + x` follows the preceding bit even across row boundaries. The seven unused high bits of the last byte stay zero. The public API still returns 242 hexadecimal digits. The crate uses safe Rust throughout with no runtime dependency on OpenCV.

**Compatibility.** All 121 bytes matched the previous Rust implementation and OpenCV 5.1.0 with IPP AVX2 in 7,965 tests covering 7,958 distinct RGB inputs. The suite checks each of the 961 bit positions, all 1,024 tile locations, ties, low contrast, photographs, rounding boundaries and every valid width and height in separate sweeps. Both Rust versions returned identical errors for 11 invalid inputs. Unit tests also compare all 1,024 tile sums with the full grayscale calculation before thresholding.

### Lossless index storage

An index can store each 242-digit hexadecimal value as 121 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 5 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. RGB to BGR conversion occurs before the OpenCV timer. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and OpenCV 5.1.0 IPP AVX2

All 5 outputs matched. Rust had a lower median in 5 of 5 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 168.6 | 168.9 | 328.1 | 1001.7 | 1372.8 | 5.931× | 5920.8 |
| 512×512 noise | 159.3 | 159.9 | 197.3 | 978.8 | 2514.7 | 6.122× | 6255.0 |
| 512×512 pattern | 159.2 | 171.9 | 348.5 | 1116.4 | 2634.7 | 6.494× | 5816.5 |
| 640×480 noise | 418.3 | 480.5 | 752.8 | 1981.8 | 3814.2 | 4.124× | 2081.1 |
| 1024×1024 noise | 210.6 | 203.0 | 354.9 | 2255.8 | 3545.5 | 11.111× | 4925.7 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 238.5 | 1066.3 | 1.96 | 40.32 | 1.26 | 7.20 |
| 512×512 noise | 289.5 | 1299.2 | 2.88 | 41.90 | 2.18 | 8.21 |
| 512×512 pattern | 217.9 | 1432.6 | 2.64 | 41.81 | 1.94 | 8.21 |
| 640×480 noise | 478.3 | 2301.2 | 2.95 | 42.29 | 2.25 | 8.21 |
| 1024×1024 noise | 263.1 | 2420.7 | 5.07 | 46.51 | 4.37 | 11.21 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 266 | 266 | 2 / 0 | 266 | 266 |
| 512×512 noise | 786,432 | 266 | 266 | 2 / 0 | 266 | 266 |
| 512×512 pattern | 786,432 | 266 | 266 | 2 / 0 | 266 | 266 |
| 640×480 noise | 921,600 | 266 | 266 | 2 / 0 | 266 | 266 |
| 1024×1024 noise | 3,145,728 | 266 | 266 | 2 / 0 | 266 | 266 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 260.0 | 69.38 | 235.4 | 3.07 | 100.01% | 296 | 0 | 0 |
| 512×512 noise | 224.3 | 4691.3 | 289.5 | 0 | 100.05% | 312 | 0 | 0 |
| 512×512 pattern | 200.1 | 4362.4 | 217.9 | 0 | 99.99% | 290 | 0 | 1 |
| 640×480 noise | 559.7 | 1829.1 | 478.3 | 0 | 100.01% | 104 | 0 | 0 |
| 1024×1024 noise | 305.3 | 14,777 | 263.1 | 0 | 99.46% | 246 | 0 | 1 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.82 | 1.96 | 1.20 | 132 | 0 |
| 512×512 noise | 2.68 | 2.88 | 2.12 | 132 | 0 |
| 512×512 pattern | 2.43 | 2.64 | 1.87 | 132 | 0 |
| 640×480 noise | 2.81 | 2.95 | 2.19 | 132 | 0 |
| 1024×1024 noise | 4.93 | 5.07 | 4.31 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Additional comparison with OpenCV 4.14.0 IPP AVX2 on the same inputs</summary>

Each row uses 21 warm calls. Match compares the complete output against the selected reference.

| Input | Median µs | p95 µs | CPU µs | Peak RSS MiB | Match |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 494.7 | 605.7 | 510.5 | 42.66 | yes |
| 512×512 noise | 480.5 | 765.3 | 543.9 | 44.14 | yes |
| 512×512 pattern | 505.1 | 633.6 | 496.6 | 44.14 | yes |
| 640×480 noise | 1448.6 | 1831.1 | 1473.8 | 44.40 | yes |
| 1024×1024 noise | 1388.0 | 2307.7 | 1517.0 | 48.64 | yes |

</details>

<details>
<summary>Measurement method</summary>

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Earlier optimization study · v4 and v5</summary>

The earlier study compared v4 and v5 using 36 batches of 13 calls per implementation and input. These medians are in µs. Wins count batches with a lower median than the preceding Rust implementation.

| Input | Prior Rust µs | Optimized Rust µs | OpenCV 5.1 µs | Time saved vs prior | OpenCV / optimized | Wins vs prior |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 476.5 | 168.9 | 923.8 | 64.5% | 5.47× | 36/36 |
| 512×512 noise | 435.5 | 160.2 | 857.1 | 63.2% | 5.35× | 36/36 |
| 512×512 pattern | 437.0 | 159.7 | 851.3 | 63.5% | 5.33× | 36/36 |
| 640×480 noise | 488.6 | 421.0 | 1721.1 | 13.8% | 4.09× | 36/36 |
| 1024×1024 noise | 446.4 | 202.8 | 1778.2 | 54.6% | 8.77× | 36/36 |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/opencv/opencv_contrib/tree/4.x/modules/img_hash/src>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-blockmean-1/blob/0c4c7ae47624a971124c01681ae90aa5468c635f/LICENSE).
