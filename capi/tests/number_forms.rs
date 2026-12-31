//! Coverage and edge cases for the generated C number forms.

use std::{path::Path, process::Command};

// Given the shared index, when C coverage is checked, then every form exists or has a reason.
#[test]
fn index_coverage() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let status = Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_dynamics.h")).unwrap();
    for line in index.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        for (column, suffix) in [(2, ""), (3, "_f32"), (5, "_ratio"), (6, "_i64")] {
            if fields[column] != "-" {
                let name = format!("rm_dynamics_{}{suffix}(", fields[1]);
                assert!(header.contains(&name), "missing indexed form {name}");
            }
        }
    }
}

use ricemath_dynamics_capi::{self as c, RmRatio};

const NULL_DETAIL: *mut c::RmDynamicsErrorDetail = core::ptr::null_mut();

// Given each indexed batch example, when each C form runs, then it agrees with the scalar C call.
#[test]
fn rayleigh_batch_examples_in_every_form() {
    let mut plain = [0.0; 1];
    let mut batch = [0.0; 1];
    let mut single = [0.0_f32; 1];
    let mut scalar_single = [0.0_f32; 1];
    // SAFETY: every pointer addresses the indicated disjoint input or output array.

    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe { c::rm_dynamics_rayleigh_ratio(0.1, 0.2, 1.0, plain.as_mut_ptr(), NULL_DETAIL) },
        0
    );
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_rayleigh_ratio_batch(
                [0.1].as_ptr(),
                [0.2].as_ptr(),
                [1.0].as_ptr(),
                1,
                batch.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        0
    );
    assert_eq!(batch, plain);
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_rayleigh_ratio_f32(
                0.1,
                0.2,
                1.0,
                scalar_single.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        0
    );
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_rayleigh_ratio_batch_f32(
                [0.1].as_ptr(),
                [0.2].as_ptr(),
                [1.0].as_ptr(),
                1,
                single.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        0
    );
    assert_eq!(single, scalar_single);
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_rayleigh_ratio_batch_ratio(
                [RmRatio { num: 1, den: 10 }].as_ptr(),
                [RmRatio { num: 1, den: 5 }].as_ptr(),
                [RmRatio { num: 1, den: 1 }].as_ptr(),
                1,
                batch.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        0
    );
    assert_eq!(batch, plain);
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe { c::rm_dynamics_rayleigh_ratio(1.0, 2.0, 1.0, plain.as_mut_ptr(), NULL_DETAIL) },
        0
    );
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_rayleigh_ratio_batch_i64(
                [1].as_ptr(),
                [2].as_ptr(),
                [1].as_ptr(),
                1,
                batch.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        0
    );
    assert_eq!(batch, plain);
}

#[test]
fn cqc_batch_examples_in_every_form() {
    let mut plain = [0.0; 1];
    let mut batch = [0.0; 1];
    let mut single = [0.0_f32; 1];
    let mut scalar_single = [0.0_f32; 1];
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe { c::rm_dynamics_cqc_correlation(1.0, 0.05, plain.as_mut_ptr(), NULL_DETAIL) },
        0
    );
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_cqc_correlation_batch(
                [1.0].as_ptr(),
                [0.05].as_ptr(),
                1,
                batch.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        0
    );
    assert_eq!(batch, plain);
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_cqc_correlation_f32(1.0, 0.05, scalar_single.as_mut_ptr(), NULL_DETAIL)
        },
        0
    );
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_cqc_correlation_batch_f32(
                [1.0].as_ptr(),
                [0.05].as_ptr(),
                1,
                single.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        0
    );
    assert_eq!(single, scalar_single);
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_cqc_correlation_batch_ratio(
                [RmRatio { num: 1, den: 1 }].as_ptr(),
                [RmRatio { num: 1, den: 20 }].as_ptr(),
                1,
                batch.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        0
    );
    assert_eq!(batch, plain);
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_cqc_correlation_batch_i64(
                [1].as_ptr(),
                [1].as_ptr(),
                1,
                batch.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        0
    );
    assert_eq!(batch, [1.0]);
}

// Given integers that f64 cannot hold, when either rounded form runs, then it rejects them unchanged.
#[test]
fn integer_precision_and_zero_denominator() {
    let big = 9_007_199_254_740_993_i64;
    let mut out = [7.0; 2];
    let mut detail = core::mem::MaybeUninit::<c::RmDynamicsErrorDetail>::uninit();
    for num in [big, -big] {
        // SAFETY: all pointers are valid for two elements and detail is writable.

        // SAFETY: inputs and output are disjoint valid buffers.
        let status = unsafe {
            c::rm_dynamics_cqc_correlation_batch_i64(
                [1, num].as_ptr(),
                [1, 1].as_ptr(),
                2,
                out.as_mut_ptr(),
                detail.as_mut_ptr(),
            )
        };
        assert_eq!(status, 257);
        // SAFETY: the preceding call initialized detail.
        let detail = unsafe { detail.assume_init_ref() };
        assert_eq!(detail.code, status);
        assert_eq!(
            // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
            unsafe {
                c::rm_dynamics_rayleigh_ratio_batch_i64(
                    [1, num].as_ptr(),
                    [1, 1].as_ptr(),
                    [1, 1].as_ptr(),
                    2,
                    out.as_mut_ptr(),
                    NULL_DETAIL,
                )
            },
            257
        );

        assert_eq!(out, [7.0; 2]);
    }
}

#[test]
fn ratio_precision_and_zero_denominator() {
    let big = 9_007_199_254_740_993_i64;
    let mut out = [7.0; 2];
    for bad in [
        RmRatio { num: big, den: 1 },
        RmRatio {
            num: 2 * big,
            den: 2,
        },
        RmRatio { num: 1, den: 0 },
    ] {
        let good = RmRatio { num: 1, den: 1 };
        // SAFETY: inputs and output are disjoint valid arrays of two elements.

        assert_eq!(
            // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
            unsafe {
                c::rm_dynamics_cqc_correlation_batch_ratio(
                    [good, bad].as_ptr(),
                    [good, good].as_ptr(),
                    2,
                    out.as_mut_ptr(),
                    NULL_DETAIL,
                )
            },
            257
        );
        assert_eq!(
            // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
            unsafe {
                c::rm_dynamics_rayleigh_ratio_batch_ratio(
                    [good, bad].as_ptr(),
                    [good, good].as_ptr(),
                    [good, good].as_ptr(),
                    2,
                    out.as_mut_ptr(),
                    NULL_DETAIL,
                )
            },
            257
        );

        assert_eq!(out, [7.0; 2]);
    }
}

#[test]
fn exactly_representable_large_integers_succeed() {
    let big = 9_007_199_254_740_993_i64;
    let mut out = [7.0; 2];
    // SAFETY: these are disjoint valid single-element buffers.

    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_cqc_correlation_batch_i64(
                [big + 1].as_ptr(),
                [1].as_ptr(),
                1,
                out.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        0
    );
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_cqc_correlation_batch_ratio(
                [RmRatio {
                    num: i64::MIN,
                    den: -1,
                }]
                .as_ptr(),
                [RmRatio { num: 1, den: 1 }].as_ptr(),
                1,
                out.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        0
    );
}

// Given a value above f32 range or a null input, when a batch runs, then no output changes.
#[test]
fn invalid_buffers_and_f32_range() {
    let mut out = [7.0_f32; 2];
    // SAFETY: nonnull pointers are valid for two elements; null is deliberately tested.

    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_cqc_correlation_batch_f32(
                [1.0, f32::INFINITY].as_ptr(),
                [1.0, 1.0].as_ptr(),
                2,
                out.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        257
    );
    assert_eq!(out, [7.0; 2]);
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_rayleigh_ratio_batch_f32(
                [1.0, 1.0].as_ptr(),
                [1.0, 1.0].as_ptr(),
                [1.0, f32::INFINITY].as_ptr(),
                2,
                out.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        769
    );
    assert_eq!(out, [7.0; 2]);
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_cqc_correlation_batch_f32(
                core::ptr::null(),
                [1.0, 1.0].as_ptr(),
                0,
                out.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        261
    );
    assert_eq!(out, [7.0; 2]);
    assert_eq!(
        // SAFETY: the test supplies disjoint valid buffers, or deliberately tests a rejected null or size.
        unsafe {
            c::rm_dynamics_cqc_correlation_batch_f32(
                [1.0, 1.0].as_ptr(),
                [1.0, 1.0].as_ptr(),
                usize::MAX,
                out.as_mut_ptr(),
                NULL_DETAIL,
            )
        },
        257
    );
}
