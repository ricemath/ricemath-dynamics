//! C caller regression coverage for the Newmark MDOF scratch-length export.

use ricemath_dynamics::newmark::newmark_mdof_work_len;
use ricemath_dynamics_capi::rm_dynamics_newmark_mdof_work_len;

#[test]
fn nonzero_orders_match_the_core_work_length() {
    // Given ordinary matrix orders, when C asks for scratch space, then its
    // scalar count must equal the core count, rather than a constant zero or one.
    for n in [1, 2, 3, 16, 100] {
        let expected = newmark_mdof_work_len(n);
        assert!(expected > 1);
        assert_eq!(rm_dynamics_newmark_mdof_work_len(n), expected, "n={n}");
    }
}

#[test]
fn zero_order_matches_the_core_work_length() {
    // Given the empty order boundary, when C asks for scratch space, then it
    // returns the core's zero count without allocating or dereferencing a pointer.
    assert_eq!(newmark_mdof_work_len(0), 0);
    assert_eq!(
        rm_dynamics_newmark_mdof_work_len(0),
        newmark_mdof_work_len(0)
    );
}

#[test]
fn saturation_boundary_matches_the_core_work_length() {
    // Find the first saturated core count without assuming a usize width or
    // duplicating the sizing formula, and exercise both adjacent orders.
    let mut finite = 0;
    let mut saturated = usize::MAX;
    while saturated - finite > 1 {
        let middle = finite + (saturated - finite) / 2;
        if newmark_mdof_work_len(middle) == usize::MAX {
            saturated = middle;
        } else {
            finite = middle;
        }
    }
    // Given orders at and around overflow, when C asks for scratch space, then
    // its exact count or saturation sentinel must match the core's result.
    assert!(newmark_mdof_work_len(finite) < usize::MAX);
    assert_eq!(newmark_mdof_work_len(saturated), usize::MAX);
    for n in [finite, saturated, saturated + 1, usize::MAX - 1, usize::MAX] {
        assert_eq!(
            rm_dynamics_newmark_mdof_work_len(n),
            newmark_mdof_work_len(n),
            "n={n}"
        );
    }
}
