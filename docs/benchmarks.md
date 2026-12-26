# Benchmarks

All times are in nanoseconds per hand. Speedup is the baseline time
divided by the xiangting time for the same calculation.

## Replacement number across libraries

| Library                                                  | Function                       | Time (ns/hand) | 95% confidence interval (ns/hand) |
| -------------------------------------------------------- | ------------------------------ | -------------: | --------------------------------: |
| xiangting                                                | `calculate_replacement_number` |           20.7 |                         20.7–20.8 |
| [shanten-dp](https://github.com/tomohxx/shanten-dp-rust) | `calc_shanten`                 |         6769.1 |                     6698.1–6845.0 |

The replacement number is the shanten number plus one. Both calls consider standard hands,
seven pairs, and thirteen orphans when applicable. The benchmark uses the overall replacement
number from xiangting and the shanten number from shanten-dp directly.

## Dedicated tile APIs versus repeated calculations

Both methods use xiangting. The [baseline](../benches/baseline.rs) first calls
`calculate_replacement_number` on the original hand, then tries one change at a time.

| Calculation       | Method                          | Time (ns/hand) | 95% confidence interval (ns/hand) |
| ----------------- | ------------------------------- | -------------: | --------------------------------: |
| Necessary tiles   | `calculate_necessary_tiles`     |           46.2 |                         46.1–46.4 |
| Necessary tiles   | Recalculate after each addition |          660.5 |                       658.0–663.1 |
| Unnecessary tiles | `calculate_unnecessary_tiles`   |           46.5 |                         46.4–46.7 |
| Unnecessary tiles | Recalculate after each removal  |          220.7 |                       220.1–221.3 |

- **Necessary tiles:** Add one tile of each type with fewer than four copies in the hand.
  Keep the types that lower the replacement number.
- **Unnecessary tiles:** Remove one tile of each type present in the hand.
  Keep the types that leave the replacement number unchanged. For a complete hand,
  the baseline returns an empty set immediately.

## Hand selection

The [generator](../benches/random_hand.rs) shuffles a 136-tile wall for each hand and chooses
a hand size uniformly from the corresponding row. Each result combines all sizes in that row.

| Calculation                       | Hand sizes (tiles)               |
| --------------------------------- | -------------------------------- |
| Replacement number                | 1, 2, 4, 5, 7, 8, 10, 11, 13, 14 |
| Necessary tiles (before drawing)  | 1, 4, 7, 10, 13                  |
| Unnecessary tiles (after drawing) | 2, 5, 8, 11, 14                  |

The [benchmark](../benches/comparison.rs) generates each pool of 10,000,000 hands before
timing, using `Pcg64Mcg` with seed 42. Each method starts at the beginning of the same pool
and advances one hand per iteration, wrapping around at the end. The position carries over
from warm-up into measurement and across samples. Criterion chooses the iteration count
for each method, so methods can start measurement at different positions and process
different numbers of hands.

Criterion collects 1,000 samples per method and uses 10,000 bootstrap resamples to
estimate the 95% confidence intervals.

## Reproduction

Run the following command from the repository root with `BENCH_HAND_POOL_SIZE` unset.
The filter selects the six measurements above.

```sh
cargo bench --locked --bench comparison -- '^(normal/shanten_number/(xiangting|shanten-dp)|normal/(necessary_tiles/3n\+1|unnecessary_tiles/3n\+2)/(xiangting|baseline))$'
```

Use the middle estimate and the two confidence bounds from each Criterion `time` line.
Convert all times to nanoseconds and calculate speedups before rounding to one decimal place.

### Measurement environment

| Item                        | Value                                                  |
| --------------------------- | ------------------------------------------------------ |
| CPU                         | Intel Core i7-11370H @ 3.30 GHz                        |
| Operating system            | Windows 11 (build 26300)                               |
| Rust compiler (`rustc -Vv`) | 1.101.0 (4fe83d837 2026-12-22), x86_64-pc-windows-msvc |
| Build flags (`RUSTFLAGS`)   | None                                                   |
| xiangting commit            | `8c5496b`                                              |
| shanten-dp version          | 0.3.3                                                  |
