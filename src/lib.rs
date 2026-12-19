//! Could a continuous path between two fixes have touched a closed geofence?
//!
//! Use one local Cartesian coordinate system, one distance unit, and one time unit.
//! Motion can change direction freely, stop, and travel at any speed up to the cap.
//! A possible route is not evidence that the route was actually taken.
//!
//! ```
//! use fastbound::{Fix, Leg, Rect, Verdict};
//!
//! let fence = Rect::new(-10, -10, 10, 10);
//! let a = Fix::new(-40, 40, 0);
//! let b = Fix::new(40, 40, 0);
//! assert_eq!(Leg::new(a, b, 9, 10)?.classify(fence), Verdict::Clear);
//! assert_eq!(Leg::new(a, b, 10, 10)?.classify(fence), Verdict::Possible);
//! # Ok::<(), fastbound::Error>(())
//! ```
#![no_std]
#![forbid(unsafe_code)]

mod geometry;

use core::fmt;
use geometry::{square, Point};

/// A measured position with a hard, inclusive Euclidean error radius.
/// A confidence percentile is not a hard bound. Use zero for an exact fix.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fix {
    center: Point,
    error: u32,
}

impl Fix {
    /// Coordinates and error radius must use the same distance unit.
    pub const fn new(x: i32, y: i32, error: u32) -> Self {
        Self {
            center: Point { x, y },
            error,
        }
    }
}

/// A closed, axis-aligned rectangle. A line or a single point is also valid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rect {
    lo: Point,
    hi: Point,
}

impl Rect {
    /// Supply opposite corners in either order.
    pub fn new(x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
        Self {
            lo: Point {
                x: x1.min(x2),
                y: y1.min(y2),
            },
            hi: Point {
                x: x1.max(x2),
                y: y1.max(y2),
            },
        }
    }
}

/// A statement about *all* admissible paths or the existence of at least one.
#[must_use]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verdict {
    /// No admissible path can touch the rectangle, including its boundary.
    Clear,
    /// At least one admissible path touches the rectangle, possibly at a fix.
    Possible,
    /// The error disks prevent a decision by these bounds. Do not discard this leg.
    Unknown,
}

/// Invalid legs are never reported as clear.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// The speed budget plus the two radii exceeds `u32::MAX` distance units.
    BudgetOverflow,
    /// Even the two closest admissible positions are too far apart.
    Inconsistent,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BudgetOverflow => "travel budget plus fix errors exceeds u32::MAX",
            Self::Inconsistent => "fixes are too far apart for the travel budget and error bounds",
        })
    }
}

impl core::error::Error for Error {}

/// A validated pair of fixes. Reuse the same leg against multiple fences.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Leg {
    from: Fix,
    to: Fix,
    travel: u32,
    outer: u32,
}

impl Leg {
    /// `elapsed * max_speed` is the largest allowed path length. Zero is valid.
    /// Round a measured speed cap up, not down, when using `Clear` for exclusion.
    ///
    /// # Errors
    /// Returns [`Error::BudgetOverflow`] if the total budget cannot be represented,
    /// or [`Error::Inconsistent`] if no motion connects the two disks in time.
    pub fn new(from: Fix, to: Fix, elapsed: u32, max_speed: u32) -> Result<Self, Error> {
        let travel = elapsed
            .checked_mul(max_speed)
            .ok_or(Error::BudgetOverflow)?;
        let outer = travel
            .checked_add(from.error)
            .and_then(|n| n.checked_add(to.error))
            .ok_or(Error::BudgetOverflow)?;
        if from.center.distance2(to.center) > square(outer) {
            return Err(Error::Inconsistent);
        }
        Ok(Self {
            from,
            to,
            travel,
            outer,
        })
    }

    /// Decide contact without assuming straight-line interpolation.
    ///
    /// Exact fixes always give a definite verdict. With errors, only [`Verdict::Clear`]
    /// is safe to filter out. The model has no obstacles or acceleration constraint.
    pub fn classify(&self, fence: Rect) -> Verdict {
        let a = self.from.center;
        let b = self.to.center;
        // Joining a feasible path to the two measured centers costs at most both radii.
        if !fence.reachable(a, b, self.outer) {
            return Verdict::Clear;
        }
        if self.travel == self.outer {
            return Verdict::Possible;
        }

        let mut inner = self.travel;
        for fix in [self.from, self.to] {
            let d2 = fence.distance2(fix.center);
            if d2 > square(self.travel + fix.error) {
                return Verdict::Clear;
            }
            // For ANY fence point we can shorten this leg by at least this much,
            // moving the endpoint toward the point, never past it. Sum <= outer.
            inner += if d2 < square(fix.error) {
                d2.isqrt() as u32
            } else {
                fix.error
            };
        }
        if inner == self.outer || fence.reachable(a, b, inner) {
            Verdict::Possible
        } else {
            Verdict::Unknown
        }
    }
}
