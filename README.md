# fastbound

**Two GPS fixes missed the fence. Could the path between them have touched it?**

**Research preview · 0.1.0-dev** · [Usage](#usage) · [How it works](#how-the-test-works) · [Verification](#reproduce-the-checks)

`fastbound` tests continuous motion against a closed rectangular geofence, without
assuming straight-line interpolation. The Rust library is dependency-free,
`no_std`, and uses integer arithmetic without allocating. The optional AnTT and
Rattle experiments are separate from the library.

## Usage

This preview is distributed as source. With `fastbound` checked out next to
your Rust project, add it to your `Cargo.toml`:

```toml
[dependencies]
fastbound = { path = "../fastbound" }
```

```rust
use fastbound::{Fix, Leg, Rect, Verdict};

fn main() -> Result<(), fastbound::Error> {
    let fence = Rect::new(-10, -10, 10, 10);
    let a = Fix::new(-40, 40, 5); // x, y, hard error radius in meters
    let b = Fix::new(40, 40, 5);
    let leg = Leg::new(a, b, 9, 10)?; // 9 seconds at up to 10 m/s
    assert_eq!(leg.classify(fence), Verdict::Possible);
    Ok(())
}
```

Validate the leg once and reuse it for multiple fences. For a conservative
candidate filter, **discard only `Clear`**:

| Result | Meaning under the model |
| --- | --- |
| `Clear` | No admissible path touches even the boundary. |
| `Possible` | At least one admissible path touches. This is not a claim about the actual path. |
| `Unknown` | The bounds do not decide the case. Keep it for closer analysis. |
| `Err(Inconsistent)` | The two disks are too far apart for the elapsed time and speed cap. |
| `Err(BudgetOverflow)` | The combined length budget exceeds the supported range. |

## Example: a missed fence

From this directory with Rust and Cargo (tested with Rust 1.89):

```sh
cargo run --locked --offline --example fence
```

```text
gap (s)  error per fix (m)  verdict
      7                  0  Inconsistent
      9                  0  Clear
     10                  0  Possible
     11                  0  Possible
      9                  4  Clear
      9                  5  Possible
```

The measurements are 80 m apart, 30 m north of the fence, with a speed cap of
10 m/s. A straight line misses the fence. The shortest visit via its top edge
takes **100 m**: two 30–40–50 triangles. At 9 seconds the exact fixes rule out a
visit. Allow 5 m of error at each end and the path `(-36,37) → (0,10) → (36,37)`
fits exactly in 90 m. The 7-second input cannot connect the exact fixes at all.

## Model and limits

- Use local planar `i32` coordinates, **not** longitude/latitude degrees. Choose
  consistent distance and time units. Projection and quantization errors are the
  caller's responsibility. A GPS confidence radius is not a hard error bound.
- Each fix denotes a closed disk. Paths may stop or turn freely; the model has
  no roads, obstacles, acceleration limits or timestamp uncertainty. The fence
  is static and axis-aligned; segments and point fences are valid.
- Elapsed time, speed cap and radii are `u32`. The maximum travel length
  `D = elapsed × max_speed` plus both radii must fit `u32`. Zero is valid.
  The motion and contact points themselves are **not** restricted to a grid.

### How the test works

For exact endpoints `A, B`, a visit is possible iff some fence point `P`
satisfies `|A−P| + |P−B| ≤ D`. Any such point gives a two-segment route. No
curved route through that point can be shorter. This is the planar projection of
a [space-time prism](https://www.mdpi.com/2220-9964/5/11/204#sec3dot1-ijgi-05-00204).

For `A` outside, the **straight segment** from `A` to any candidate `P` first
meets one of at most two sides facing `A`. Replacing `P` by that first crossing
cannot increase the two-segment length, so only those sides need checking.
[The kernel](src/geometry.rs) reflects endpoints onto opposite sides of the
edge line and checks the crossing as a rational number. If the crossing lies
outside the edge, the minimum is at the nearer corner along that line. For
squared distances `s, t` to that corner and `k = D²`, the exact test is:

```text
s + t ≤ k   AND   4st ≤ (k − (s + t))²
```

The first guard preserves the sign before squaring and bounds the products:
`4st ≤ (s + t)² ≤ k² < 2¹²⁸`. With exact fixes, the result is always decisive.

With radii `r₁, r₂`, the true length needed at `P` is the sum of distances
from `P` to each disk. [The classifier](src/lib.rs) first tests the centers
with budget `D + r₁ + r₂`. Failure excludes every admissible visit. It also
checks whether either disk alone is too far from the fence. To certify a visit,
it credits each radius only up to the **rounded-down distance from its center to
the fence**. That much length can be saved toward every contact point without
overshooting it. When the two tests disagree, it returns `Unknown`.

## Reproduce the checks

```sh
cargo test --locked --offline
cargo bench --locked --offline --bench fence
```

[Boundary tests](tests/boundaries.rs) cover sub-grid contacts, near ties,
degenerate fences, overflow and uncertainty. An independent [numerical oracle](tests/oracle.rs)
checks a small grid of 1,049,760 fix, fence and budget combinations:

- 183,492 inputs must be rejected as inconsistent.
- 838,452 definitive results are compared with a numerical minimum of the
  distance to both disks over the fence (`1e-8` tolerance).
- 27,816 results are `Unknown`. These are allowed only with uncertain fixes.

Reversing the fixes must preserve every valid verdict, including `Unknown`.
These counts describe the synthetic grid, not expected performance on GPS data.
This is a test, not a proof.

The benchmark scans a warm grid of 8,192 synthetic fences for one prevalidated
leg, counting verdicts. It reports the median of 21 samples of 32 scans each,
in ns/fence. It excludes data loading, projection, leg construction and indexing;
it is not a single-query latency measurement.

### Optional proof and native experiment

The library and Rust tests require **no sibling checkout**. For the standalone
proofs, use a trusted `../rattle-arm64` checkout with AnTT built at
`antt/target/release/antt` ([build instructions at the tested revision](https://github.com/bruce3401/rattle-arm64/blob/9810c35c3da90d57799e0645af5cd86f140fbfc2/rattle/tools/macos-arm64/README.md)).

```sh
(cd proofs && ../../rattle-arm64/antt/target/release/antt check --no-cache src)
```

- [AnTT](proofs/src/Lib.antt) checks equivalence of the corner predicate for
  **natural leg lengths** and the guarded `u128` product bounds for arbitrary
  natural squared distances. The latter also covers non-perfect squares.
- [Rattle](rattle/corner_slack.rt) computes only the guarded subtraction
  `k − (s + t)` on runtime `u64` inputs. A [standalone harness](rattle/check.rs)
  compares the native ARM64 result and the resulting corner decisions to Rust.
  `sh rattle/check.sh` requires Apple Silicon macOS, Xcode command line tools
  and the experimental `--leaf` backend. **The proof revision above does not
  include that backend.** Skip the native experiment unless you have it.

Neither check proves the real-valued geometry, uncertainty model, Rust implementation,
FFI or native executable. This is a research preview, not a safety certification.

## Found a counterexample?

The most useful bug report is a small **synthetic** case: both `(x, y, radius)`
fixes, the time gap, speed cap, opposite fence corners and the verdict you saw.
For a suspected false `Clear`, include an admissible route through a contact
point. Please don't upload real GPS tracks or identifying locations.

[Apache-2.0](LICENSE)
