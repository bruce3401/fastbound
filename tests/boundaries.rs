use fastbound::{Error, Fix, Leg, Rect, Verdict::*};

#[test]
fn nine_seconds_changes_at_five_meters_of_error() {
    let fence = Rect::new(10, 10, -10, -10);
    let leg = |seconds, r| Leg::new(Fix::new(-40, 40, r), Fix::new(40, 40, r), seconds, 10);
    assert_eq!(leg(7, 0), Err(Error::Inconsistent));
    assert_eq!(leg(9, 0).unwrap().classify(fence), Clear);
    assert_eq!(leg(10, 0).unwrap().classify(fence), Possible);
    assert_eq!(leg(9, 4).unwrap().classify(fence), Clear);
    // (-36,37) -> (0,10) -> (36,37) has length 45 + 45.
    assert_eq!(leg(9, 5).unwrap().classify(fence), Possible);
}

#[test]
fn contact_can_be_strictly_between_grid_points() {
    // A 3-4-5 path via (3/4, 0). No integer point on the edge works.
    let leg = Leg::new(Fix::new(0, 1, 0), Fix::new(3, 3, 0), 1, 5).unwrap();
    assert_eq!(leg.classify(Rect::new(0, 0, 1, 0)), Possible);
    assert_eq!(leg.classify(Rect::new(0, 0, 0, 0)), Clear);
    assert_eq!(leg.classify(Rect::new(1, 0, 1, 0)), Clear);
}

#[test]
fn corner_contact_includes_equality_but_not_a_negative_slack() {
    let fence = Rect::new(0, 0, 8, 8);
    let visit = |budget| {
        Leg::new(Fix::new(-3, -4, 0), Fix::new(-5, -12, 0), 1, budget)
            .unwrap()
            .classify(fence)
    };
    assert_eq!(visit(17), Clear);
    assert_eq!(visit(18), Possible);
    // Squaring a negative slack without checking its sign would accept this.
    let p = Fix::new(-1, -1, 0);
    assert_eq!(Leg::new(p, p, 0, 10).unwrap().classify(fence), Clear);
}

#[test]
fn a_disk_overlapping_the_fence_does_not_certify_contact() {
    let a = Fix::new(0, 0, 5);
    let b = Fix::new(10, 0, 0);
    let fence = Rect::new(1, -1, 4, 1);
    for (from, to) in [(a, b), (b, a)] {
        let leg = Leg::new(from, to, 6, 1).unwrap();
        assert_eq!(leg.classify(fence), Unknown);
        assert_eq!(leg.classify(Rect::new(1, -1, 3, 1)), Clear);
        assert_eq!(leg.classify(Rect::new(4, 0, 4, 0)), Possible);
    }
}

#[test]
fn fractional_radius_credit_must_round_down() {
    // B can only reach (1,0), which is sqrt(5) from A, outside A's disk.
    // Crediting 2 instead of floor(sqrt(2)) would incorrectly return Possible.
    let a = Fix::new(-1, 1, 2);
    let b = Fix::new(1, 1, 0);
    let fence = Rect::new(0, -1, 2, 0);
    for (from, to) in [(a, b), (b, a)] {
        assert_eq!(Leg::new(from, to, 1, 1).unwrap().classify(fence), Unknown);
    }
}

#[test]
fn zero_motion_allows_a_shared_point_only() {
    let a = Fix::new(-3, 0, 3);
    let b = Fix::new(2, 0, 2);
    for (gap, speed) in [(0, 5), (10, 0)] {
        let leg = Leg::new(a, b, gap, speed).unwrap();
        assert_eq!(leg.classify(Rect::new(0, 0, 0, 0)), Possible);
        assert_eq!(leg.classify(Rect::new(0, 1, 0, 2)), Clear);
    }
}

#[test]
fn rejects_budget_overflow_without_wrapping() {
    let p = Fix::new(0, 0, 0);
    let q = Fix::new(0, 0, 1);
    assert_eq!(Leg::new(p, p, u32::MAX, 2), Err(Error::BudgetOverflow));
    assert_eq!(Leg::new(q, p, 1, u32::MAX), Err(Error::BudgetOverflow));
    assert_eq!(Leg::new(p, q, 1, u32::MAX), Err(Error::BudgetOverflow));
}

#[test]
fn full_coordinate_range_uses_wide_intermediates() {
    let (min, max) = (i32::MIN, i32::MAX);
    let a = Fix::new(min, min, 0);
    let b = Fix::new(max, min, 0);
    let c = Fix::new(max, max, 0);
    assert_eq!(Leg::new(a, c, 1, u32::MAX), Err(Error::Inconsistent));
    let across = Leg::new(a, b, 1, u32::MAX).unwrap();
    assert_eq!(across.classify(Rect::new(0, min, 0, max)), Possible);
    assert_eq!(across.classify(Rect::new(0, min + 1, 0, max)), Clear);
    let back = Leg::new(a, a, 1, u32::MAX).unwrap();
    assert_eq!(back.classify(Rect::new(min, max, max, max)), Clear);
    assert_eq!(back.classify(Rect::new(max, max, max, max)), Clear);
    // The true length is just over 4 billion, but rounds to 4 billion in f64.
    let p = Fix::new(-2_000_000_000, -1, 0);
    let origin = Rect::new(0, 0, 0, 0);
    assert_eq!(
        Leg::new(p, p, 1, 4_000_000_000).unwrap().classify(origin),
        Clear
    );
    assert_eq!(
        Leg::new(p, p, 1, 4_000_000_001).unwrap().classify(origin),
        Possible
    );
}
