//! Every function with a small enough domain is checked on all of it against
//! plain integer arithmetic; the rest are property tests.

use proptest::prelude::*;
use silo_core::algebra::{convolve, det_3x3, dot, eval_poly, quantize, trace_3x3};
use silo_core::analysis::{
    cumulative_sum, forward_difference, local_extrema, num_transitions, ternary_entropy,
};
use silo_core::geometry::{
    chebyshev_distance, manhattan_distance, reflect, rotate_90, squared_distance, ternary_sphere,
};
use silo_core::trits::{Negative, Neutral, Positive};
use silo_core::Ternary;

const ALL: [Ternary; 3] = [Negative, Neutral, Positive];

fn v(t: Ternary) -> i64 {
    i64::from(t.to_i8())
}

/// The balanced representative of `n` mod 3.
fn m3(n: i64) -> Ternary {
    ALL[(n + 1).rem_euclid(3) as usize]
}

/// The `n`-th of the `3^len` sequences of length `len`.
fn nth(mut n: usize, len: usize) -> Vec<Ternary> {
    (0..len)
        .map(|_| {
            let t = ALL[n % 3];
            n /= 3;
            t
        })
        .collect()
}

#[test]
fn every_3x3_matrix() {
    for n in 0..3usize.pow(9) {
        let t = nth(n, 9);
        let m = [[t[0], t[1], t[2]], [t[3], t[4], t[5]], [t[6], t[7], t[8]]];
        let a: Vec<i64> = t.iter().map(|&x| v(x)).collect();
        let det = a[0] * (a[4] * a[8] - a[5] * a[7]) - a[1] * (a[3] * a[8] - a[5] * a[6])
            + a[2] * (a[3] * a[7] - a[4] * a[6]);
        assert_eq!(det_3x3(&m), m3(det), "{m:?}");
        assert_eq!(trace_3x3(&m), m3(a[0] + a[4] + a[8]), "{m:?}");
    }
}

#[test]
fn every_polynomial_up_to_degree_four() {
    for len in 0..=5 {
        for n in 0..3usize.pow(len) {
            let c = nth(n, len as usize);
            for x in ALL {
                let sum: i64 = c.iter().zip(0..).map(|(&k, i)| v(k) * v(x).pow(i)).sum();
                assert_eq!(eval_poly(&c, x), m3(sum), "{c:?} at {x}");
            }
        }
    }
}

#[test]
fn every_pair_of_points_in_the_cube() {
    for i in 0..27 {
        for j in 0..27 {
            let (a, b) = (nth(i, 3), nth(j, 3));
            let d: Vec<i64> = a.iter().zip(&b).map(|(&x, &y)| v(x) - v(y)).collect();
            let l1: i64 = d.iter().map(|x| x.abs()).sum();
            let l2: i64 = d.iter().map(|x| x * x).sum();
            let max = d.iter().map(|x| x.abs()).max().unwrap();
            assert_eq!(manhattan_distance(&a, &b) as i64, l1);
            assert_eq!(squared_distance(&a, &b) as i64, l2);
            assert_eq!(chebyshev_distance(&a, &b) as i64, max);
            let inner: i64 = a.iter().zip(&b).map(|(&x, &y)| v(x) * v(y)).sum();
            assert_eq!(dot(&a, &b), m3(inner));
        }
    }
}

#[test]
fn rotation_and_reflection_on_every_point() {
    for x in ALL {
        for y in ALL {
            let once = rotate_90((x, y));
            assert_eq!(once, (-y, x));
            assert_eq!(rotate_90(rotate_90(rotate_90(once))), (x, y));
            assert_eq!(reflect(&reflect(&[x, y])), [x, y]);
        }
    }
}

#[test]
fn spheres() {
    assert_eq!(ternary_sphere(0), [vec![Neutral; 3]]);
    assert_eq!(ternary_sphere(1).len(), 26);
    assert!(ternary_sphere(2).is_empty());
}

#[test]
fn mismatched_lengths_panic() {
    let (a, b) = ([Positive], [Positive, Negative]);
    for f in [
        |a: &[Ternary], b: &[Ternary]| {
            dot(a, b);
        },
        |a: &[Ternary], b: &[Ternary]| {
            manhattan_distance(a, b);
        },
        |a: &[Ternary], b: &[Ternary]| {
            squared_distance(a, b);
        },
        |a: &[Ternary], b: &[Ternary]| {
            chebyshev_distance(a, b);
        },
    ] {
        assert!(std::panic::catch_unwind(|| f(&a, &b)).is_err());
    }
}

#[test]
fn quantize_thresholds() {
    for (x, t) in [
        (-0.5, Neutral),
        (0.5, Neutral),
        (-0.51, Negative),
        (0.51, Positive),
        (f64::NAN, Neutral),
        (f64::INFINITY, Positive),
        (f64::NEG_INFINITY, Negative),
    ] {
        assert_eq!(quantize(x), t, "{x}");
    }
}

fn seq(max: usize) -> impl Strategy<Value = Vec<Ternary>> {
    prop::collection::vec(prop::sample::select(ALL.to_vec()), 0..max)
}

proptest! {
    #[test]
    fn convolution_is_polynomial_multiplication(a in seq(40), b in seq(40)) {
        let c = convolve(&a, &b);
        prop_assert_eq!(&c, &convolve(&b, &a));
        if !a.is_empty() && !b.is_empty() {
            for x in ALL {
                prop_assert_eq!(eval_poly(&c, x), eval_poly(&a, x) * eval_poly(&b, x));
            }
        }
    }

    #[test]
    fn difference_undoes_cumulative_sum(a in seq(100)) {
        let sums = cumulative_sum(&a);
        prop_assert_eq!(forward_difference(&sums), a.get(1..).unwrap_or(&[]).to_vec());
    }

    #[test]
    fn sequence_statistics_stay_in_range(a in seq(100)) {
        let h = ternary_entropy(&a);
        prop_assert!((0.0..=3f64.log2() + 1e-12).contains(&h));
        prop_assert!(num_transitions(&a) <= a.len().saturating_sub(1));
        for i in local_extrema(&a) {
            prop_assert!((a[i] > a[i - 1]) == (a[i] > a[i + 1]));
            prop_assert!(a[i] != a[i - 1] && a[i] != a[i + 1]);
        }
    }
}
