use crate::Rect;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Point {
    pub x: i32,
    pub y: i32,
}

pub(super) fn square(n: u32) -> u128 {
    u128::from(n) * u128::from(n)
}

impl Point {
    pub fn distance2(self, other: Self) -> u128 {
        square(self.x.abs_diff(other.x)) + square(self.y.abs_diff(other.y))
    }

    fn swapped(self) -> Self {
        Self {
            x: self.y,
            y: self.x,
        }
    }
}

impl Rect {
    fn nearest(self, p: Point) -> Point {
        Point {
            x: p.x.clamp(self.lo.x, self.hi.x),
            y: p.y.clamp(self.lo.y, self.hi.y),
        }
    }

    pub(super) fn distance2(self, p: Point) -> u128 {
        p.distance2(self.nearest(p))
    }

    /// Is min_{p in rectangle} (|a-p| + |p-b|) <= budget?
    pub(super) fn reachable(self, a: Point, b: Point, budget: u32) -> bool {
        let k = square(budget);
        let near = self.nearest(a);
        if a == near {
            return a.distance2(b) <= k;
        }
        // The segment from a to any contact first crosses one of the sides
        // facing a. Replacing the contact with that crossing cannot add length.
        (a.x != near.x && via_edge(a, b, near.x, self.lo.y, self.hi.y, k))
            || (a.y != near.y
                && via_edge(a.swapped(), b.swapped(), near.y, self.lo.x, self.hi.x, k))
    }
}

/// Shortest broken path via {x} × [lo, hi]. `a` is strictly off the edge line.
fn via_edge(a: Point, b: Point, x: i32, lo: i32, hi: i32, k: u128) -> bool {
    // Unfold the path: put the endpoints on opposite sides of the line.
    // The optimal crossing ordinate is y_num / span; never round it to a grid.
    let da = i128::from(a.x.abs_diff(x));
    let db = i128::from(b.x.abs_diff(x));
    let span = da + db;
    let y_num = db * i128::from(a.y) + da * i128::from(b.y);
    let y = if y_num < span * i128::from(lo) {
        lo
    } else if y_num > span * i128::from(hi) {
        hi
    } else {
        return (span * span) as u128 + square(a.y.abs_diff(b.y)) <= k;
    };
    // The length is convex in y, so the nearer end of the interval minimizes it.
    let corner = Point { x, y };
    via_corner(a.distance2(corner), b.distance2(corner), k)
}

fn via_corner(s: u128, t: u128, k: u128) -> bool {
    // sqrt(s) + sqrt(t) <= sqrt(k). Guard the sign BEFORE squaring again.
    // s+t can take 66 bits; after the guard, 4st <= (s+t)^2 <= k^2 < 2^128.
    let Some(slack) = k.checked_sub(s + t) else {
        return false;
    };
    4 * s * t <= slack * slack
}
