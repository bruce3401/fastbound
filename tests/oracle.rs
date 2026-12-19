use fastbound::{Error, Fix, Leg, Rect, Verdict};

type Disk = (i32, i32, u32);

fn distance((cx, cy, radius): Disk, x: f64, y: f64) -> f64 {
    let dx = x - f64::from(cx);
    let dy = y - f64::from(cy);
    ((dx * dx + dy * dy).sqrt() - f64::from(radius)).max(0.0)
}

// Distance to a disk is convex, so ternary search works even with flat minima.
fn edge_min(mut hi: f64, cost: impl Fn(f64) -> f64) -> f64 {
    let mut lo = 0.0;
    for _ in 0..64 {
        let third = (hi - lo) / 3.0;
        if cost(lo + third) <= cost(hi - third) {
            hi -= third;
        } else {
            lo += third;
        }
    }
    cost((lo + hi) / 2.0)
}

fn min_travel(a: Disk, b: Disk, width: f64, height: f64) -> f64 {
    // At a given contact point the two closest admissible endpoints can be
    // chosen independently and joined to it by straight segments.
    let cost = |x, y| distance(a, x, y) + distance(b, x, y);

    // Dividing the center segment in the ratio of the radii gives a global
    // minimizer: it's in both disks if they overlap, in the gap otherwise.
    let t = if a.2 + b.2 == 0 {
        0.5
    } else {
        f64::from(a.2) / f64::from(a.2 + b.2)
    };
    let x = f64::from(a.0) + t * f64::from(b.0 - a.0);
    let y = f64::from(a.1) + t * f64::from(b.1 - a.1);
    if (0.0..=width).contains(&x) && (0.0..=height).contains(&y) {
        return cost(x, y);
    }

    // Otherwise moving toward that minimizer from any interior point reaches
    // the boundary without increasing cost, by convexity.
    edge_min(width, |x| cost(x, 0.0))
        .min(edge_min(width, |x| cost(x, height)))
        .min(edge_min(height, |y| cost(0.0, y)))
        .min(edge_min(height, |y| cost(width, y)))
}

fn check_budgets(a: Disk, b: Disk, w: i32, h: i32) {
    let (ax, ay, ra) = a;
    let (bx, by, rb) = b;
    let separation_sq = (ax - bx) * (ax - bx) + (ay - by) * (ay - by);
    let minimum = min_travel(a, b, f64::from(w), f64::from(h));
    let from = Fix::new(ax, ay, ra);
    let to = Fix::new(bx, by, rb);
    let fence = Rect::new(0, 0, w, h);
    for budget in 0..=9 {
        let reach = budget + ra + rb;
        let leg = Leg::new(from, to, 1, budget);
        if reach * reach < separation_sq as u32 {
            assert_eq!(
                leg,
                Err(Error::Inconsistent),
                "{a:?} -> {b:?}, budget={budget}"
            );
            continue;
        }
        let actual = leg.unwrap().classify(fence);
        // The exact kernel chooses sides facing its first fix. Swapping fixes
        // may change the sides tested, but must not change even an Unknown.
        let reverse = Leg::new(to, from, 1, budget).unwrap().classify(fence);
        assert_eq!(
            actual, reverse,
            "{a:?} -> {b:?}, rect=(0,0)..({w},{h}), budget={budget}"
        );
        if actual == Verdict::Unknown && ra + rb > 0 {
            continue;
        }
        // Allow for closed-boundary ties: the search interval is under 2e-11
        // and the cost is 2-Lipschitz.
        let expected = if minimum <= f64::from(budget) + 1e-8 {
            Verdict::Possible
        } else {
            Verdict::Clear
        };
        assert_eq!(
            actual, expected,
            "{a:?} -> {b:?}, rect=(0,0)..({w},{h}), budget={budget}, minimum={minimum}"
        );
    }
}

#[test]
fn exhaustive_small_grid_matches_minimum_travel() {
    let mut disks = Vec::new();
    for x in -2..=3 {
        for y in -2..=3 {
            // Radius two also exercises fractional credits such as floor(sqrt(2)).
            for radius in 0..=2 {
                disks.push((x, y, radius));
            }
        }
    }

    for &a in &disks {
        for &b in &disks {
            for w in 0..=2 {
                for h in 0..=2 {
                    check_budgets(a, b, w, h);
                }
            }
        }
    }
}
