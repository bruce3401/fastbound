//! Optional Apple Silicon experiment, never linked into the library.
use fastbound::{Fix, Leg, Rect, Verdict};

unsafe extern "C" {
    fn rattle_corner_slack(budget_sq: u64, sum_sq: u64) -> u64;
}

fn main() {
    // Both fixes are southwest of the box, so the shortest visit uses (0,0).
    let fence = Rect::new(0, 0, 10, 10);
    let mut calls = 0;
    for x in [1, 2, 3, 7, 31, i32::MAX] {
        for y in [1, 3, 4, 12, 50, i32::MAX] {
            let a = Fix::new(-x, -1, 0);
            let b = Fix::new(-1, -y, 0);
            let s = (x as u128).pow(2) + 1;
            let t = (y as u128).pow(2) + 1;
            for budget in (1..=96).chain([u32::MAX]) {
                let k = u128::from(budget).pow(2);
                if s + t > k {
                    continue;
                }
                // SAFETY: the linked leaf takes two u64s by value, with s+t <= k < 2^64.
                let slack = unsafe { rattle_corner_slack(k as u64, (s + t) as u64) };
                assert_eq!(u128::from(slack), k - (s + t));
                let fits = 4 * s * t <= u128::from(slack).pow(2);
                let leg = Leg::new(a, b, 1, budget).unwrap();
                let expected = if fits {
                    Verdict::Possible
                } else {
                    Verdict::Clear
                };
                assert_eq!(leg.classify(fence), expected);
                calls += 1;
            }
        }
    }
    println!("Rattle ARM64: {calls} guarded slack values and corner decisions matched Rust");
}
