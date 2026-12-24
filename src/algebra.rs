//! Algebra on the balanced ternary ring Z₃ = {-1, 0, +1}.
//!
//! Core operations: polynomial evaluation, linear algebra, and
//! algebraic invariants over the ternary field.

use ternary_types::Ternary::{self, Negative, Neutral, Positive};
use ternary_types::{TernaryConvertible, TritVector};

/// Evaluate a polynomial with ternary coefficients at a ternary point.
///
/// P(x) = c₀ + c₁·x + c₂·x² + …, computed mod 3. An empty slice is the zero
/// polynomial.
pub fn eval_poly(coeffs: &[Ternary], x: Ternary) -> Ternary {
    // Horner's method in Z₃
    let mut result = Neutral;
    for &c in coeffs.iter().rev() {
        result = result * x + c;
    }
    result
}

/// The trace of a 3×3 ternary matrix, mod 3.
pub fn trace_3x3(m: &[[Ternary; 3]; 3]) -> Ternary {
    m[0][0] + m[1][1] + m[2][2]
}

/// Determinant of a 3×3 ternary matrix, mod 3.
pub fn det_3x3(m: &[[Ternary; 3]; 3]) -> Ternary {
    let [[a, b, c], [d, e, f], [g, h, i_]] = *m;

    // det = a(ei - fh) - b(di - fg) + c(dh - eg)
    a * (e * i_ - f * h) - b * (d * i_ - f * g) + c * (d * h - e * g)
}

/// Compute the Hamming weight (number of non-zero trits) of a vector.
pub fn hamming_weight(v: &[Ternary]) -> usize {
    v.iter().filter(|t| t.is_nonzero()).count()
}

/// Ternary inner product (dot product) of two vectors, mod 3.
///
/// # Panics
///
/// Panics if the lengths differ.
pub fn dot(a: &[Ternary], b: &[Ternary]) -> Ternary {
    TritVector::new(a).dot(&TritVector::new(b))
}

/// Quantize a float to a trit: below `-0.5` is `Negative`, above `0.5` is
/// `Positive`, everything else (including NaN) is `Neutral`.
///
/// This is a threshold, not a sign: `quantize(0.3)` is `Neutral`.
pub fn quantize(x: f64) -> Ternary {
    x.to_ternary()
}

/// Convolution of two ternary sequences (mod 3): the coefficients of the
/// product of the two polynomials. The result has `a.len() + b.len() - 1`
/// trits, or none if either input is empty.
pub fn convolve(a: &[Ternary], b: &[Ternary]) -> Vec<Ternary> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    // Add up ordinary numbers and take them mod 3 once at the end: a plain sum
    // over a whole row is something the compiler can do many trits at a time.
    let b: Vec<i32> = b.iter().map(|&t| i32::from(i8::from(t))).collect();
    let mut sums = vec![0i32; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        let x = i32::from(i8::from(x));
        if x != 0 {
            for (sum, &y) in sums[i..].iter_mut().zip(&b) {
                *sum += x * y;
            }
        }
    }
    sums.into_iter()
        .map(|sum| match sum.rem_euclid(3) {
            0 => Neutral,
            1 => Positive,
            _ => Negative,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eval_poly() {
        // P(x) = +1 + 0·x + (-1)·x²
        let coeffs = [Positive, Neutral, Negative];
        assert_eq!(
            eval_poly(&coeffs, Positive),
            Positive + -Positive * Positive + Neutral
        );
    }

    #[test]
    fn test_det_3x3_identity() {
        let eye: [[Ternary; 3]; 3] = [
            [Positive, Neutral, Neutral],
            [Neutral, Positive, Neutral],
            [Neutral, Neutral, Positive],
        ];
        assert_eq!(det_3x3(&eye), Positive);
    }

    #[test]
    fn test_det_3x3_zero_row() {
        let m: [[Ternary; 3]; 3] = [
            [Positive, Neutral, Neutral],
            [Neutral, Positive, Neutral],
            [Neutral, Neutral, Neutral],
        ];
        assert_eq!(det_3x3(&m), Neutral);
    }

    #[test]
    fn test_hamming_weight() {
        let v = [Positive, Neutral, Negative, Neutral];
        assert_eq!(hamming_weight(&v), 2);
    }

    #[test]
    fn test_quantize() {
        assert_eq!(quantize(1.5), Positive);
        assert_eq!(quantize(0.0), Neutral);
        assert_eq!(quantize(-2.0), Negative);
    }

    #[test]
    fn test_convolve() {
        let a = [Positive, Positive];
        let b = [Negative, Positive];
        // (1 + 1x)(-1 + 1x) = -1 + 0x + 1x²
        let c = convolve(&a, &b);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0], Negative);
        assert_eq!(c[1], Neutral);
        assert_eq!(c[2], Positive);
    }

    #[test]
    fn convolve_follows_the_definition() {
        let mut seed = 1u32;
        let mut trits = |n: usize| -> Vec<Ternary> {
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    [Negative, Neutral, Positive][(seed >> 16) as usize % 3]
                })
                .collect()
        };
        for (n, m) in [(0, 3), (1, 1), (1, 9), (7, 5), (40, 33), (130, 3)] {
            let (a, b) = (trits(n), trits(m));
            let mut slow = vec![Neutral; if n * m == 0 { 0 } else { n + m - 1 }];
            for (i, &x) in a.iter().enumerate() {
                for (j, &y) in b.iter().enumerate() {
                    slow[i + j] = slow[i + j] + x * y;
                }
            }
            assert_eq!(convolve(&a, &b), slow, "{n} by {m}");
        }
    }
}
