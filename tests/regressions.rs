//! Each of these failed before the fix it names.

use silo_core::algebra::convolve;
use silo_core::analysis::{autocorrelation, local_extrema};
use silo_core::trits::{Negative, Neutral, Positive};

/// The sum was accumulated in an `i8` and overflowed past 127 terms.
#[test]
fn autocorrelation_of_a_long_sequence() {
    assert_eq!(autocorrelation(&[Positive; 200], 0), 1.0);
    assert_eq!(autocorrelation(&[Negative; 1000], 3), 1.0);
}

/// `n + m - 1` underflowed, and one empty side gave a run of zeros.
#[test]
fn convolution_with_an_empty_sequence_is_empty() {
    assert!(convolve(&[], &[]).is_empty());
    assert!(convolve(&[], &[Positive, Positive]).is_empty());
    assert!(convolve(&[Positive], &[]).is_empty());
}

/// Extrema were read off mod-3 differences, where a rise of 2 looks like a fall.
#[test]
fn extrema_follow_the_order_of_values() {
    assert_eq!(local_extrema(&[Neutral, Positive, Negative]), [1]);
    assert_eq!(local_extrema(&[Negative, Positive, Neutral]), [1]);
    assert_eq!(local_extrema(&[Positive, Negative, Positive]), [1]);
    assert!(local_extrema(&[Negative, Neutral, Positive]).is_empty());
}
