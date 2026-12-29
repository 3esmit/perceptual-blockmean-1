# blockmean-1

Version 0.1.0

OpenCV-style BlockMeanHash mode 1 in Rust using overlapping image blocks.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| OpenCV 5.1.0 IPP AVX2 | **83.67%** | 4.12×–11.11× | 5/5 | 5/5 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-blockmean-1.git --branch main blockmean-1
```

```rust
use blockmean_1::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = blockmean_1::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 242-digit hexadecimal string. Compare the 961 window bits by Hamming distance. Only the low bit of the final byte carries data.

A 16×16 window advances eight pixels at a time across a 256×256 grayscale image. Each window sets a bit when its mean reaches or exceeds the image mean. Bits run across row boundaries, least significant bit first.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. OpenCV 5.1.0 IPP AVX2

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **83.14% less** | 5.93× | 168.895 | 1,001.73 |
| 512×512 noise | **83.67% less** | 6.12× | 159.872 | 978.751 |
| 512×512 pattern | **84.60% less** | 6.49× | 171.925 | 1,116.418 |
| 640×480 noise | **75.75% less** | 4.12× | 480.523 | 1,981.777 |
| 1024×1024 noise | **91.00% less** | 11.11× | 203.017 | 2,255.77 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 328.1 | 1372.8 | 5920.8 |
| 512×512 noise | 197.3 | 2514.7 | 6255.0 |
| 512×512 pattern | 348.5 | 2634.7 | 5816.5 |
| 640×480 noise | 752.8 | 3814.2 | 2081.1 |
| 1024×1024 noise | 354.9 | 3545.5 | 4925.7 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 238.5 | 1066.3 | 1.96 | 40.32 | 1.26 | 7.20 |
| 512×512 noise | 289.5 | 1299.2 | 2.88 | 41.90 | 2.18 | 8.21 |
| 512×512 pattern | 217.9 | 1432.6 | 2.64 | 41.81 | 1.94 | 8.21 |
| 640×480 noise | 478.3 | 2301.2 | 2.95 | 42.29 | 2.25 | 8.21 |
| 1024×1024 noise | 263.1 | 2420.7 | 5.07 | 46.51 | 4.37 | 11.21 |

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

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. RGB to BGR conversion occurs before the OpenCV timer. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

Rust converts one RGB row at a time to grayscale and accumulates column sums over eight rows. Each group of eight adjacent columns gives one tile sum. Temporary rows and sums live on the stack.

Mode 1 keeps a 32×32 grid of tile sums. Each group of four adjacent tiles forms a 16×16 window. An interior tile contributes to four windows but only once to the image mean. Summing the overlapping windows to compute that mean would give extra weight to interior pixels.

- At 256×256 the algorithm reads the original rows directly.
- When each axis shrinks by a factor of two or four, the four central samples have equal weights. Rust adds their values per channel and rounds once with `(sum + 2) >> 2`.
- For other sizes, Rust computes the same fixed-point interpolation weights as OpenCV, preserving the reciprocal scale and ties-to-even rounding. It caches two horizontally interpolated rows and delays rounding to RGB8 until after vertical interpolation.

Each channel is rounded before grayscale conversion. The threshold is `ceil(image_sum / 256)` because a window covers 1/256 of the image. Comparing each integer window sum against that threshold is equivalent to `window_sum * 256 >= image_sum`, including ties. A tile sums to at most 16,320 and a window to at most 65,280. Both fit in `u16`. The full image sum uses `u32`.

The implementation packs all 31×31 decisions into a fixed 121-byte buffer. Bit `31*y + x` follows the preceding bit even across row boundaries. The seven unused high bits of the last byte stay zero. The crate uses safe Rust throughout with no runtime dependency on OpenCV.

**Compatibility.** All 121 bytes match OpenCV 5.1.0 with IPP AVX2 in 7,965 cases covering 7,958 distinct RGB inputs. The suite exercises every bit position, ties, low contrast, photographs, rounding boundaries and every valid width and height in separate sweeps. It also checks 11 invalid inputs. Unit tests compare all 1,024 tile sums with the full grayscale calculation before thresholding.

### Lossless index storage

An index can store each 242-digit hexadecimal value as 121 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/opencv/opencv_contrib/tree/4.x/modules/img_hash/src>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-blockmean-1/blob/main/LICENSE).
