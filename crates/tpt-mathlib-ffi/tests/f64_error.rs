//! Measures how far an `f64` target's result is from the exact rational result.
//!
//! This is test-time evidence, not a proof. The generated `f64` wrapper does not
//! check the result. These tests show the measurement works on targets with a
//! known error: IEEE addition and multiplication are correctly rounded, so their
//! error is at most half an ulp, and an `f32` computation is far worse.

use tpt_math_exact::{BigInt, BigRational};

/// A deterministic xorshift generator, so the samples are the same on every run.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A finite `f64` with a mantissa in [0, 1) and an exponent in [-100, 100].
    fn sample(&mut self) -> f64 {
        let mantissa = (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
        let exponent = (self.next_u64() % 201) as i32 - 100;
        let sign = if self.next_u64() & 1 == 0 { 1.0 } else { -1.0 };
        sign * mantissa * 2f64.powi(exponent)
    }
}

/// The spacing of `f64` values at `x`. For zero, the smallest subnormal.
fn ulp_of(x: f64) -> f64 {
    let m = x.abs();
    m.next_up() - m
}

/// The error of `got` against the exact rational `exact`, in ulps at `got`.
fn error_in_ulps(got: f64, exact: &BigRational) -> f64 {
    let got_exact = BigRational::from_float(got).expect("finite result");
    let diff = (exact.clone() - got_exact).abs();
    diff.to_f64_up() / ulp_of(got)
}

/// The largest error over `samples` pairs, skipping results that overflow.
fn max_error_ulps(
    samples: usize,
    target: impl Fn(f64, f64) -> f64,
    exact: impl Fn(&BigRational, &BigRational) -> BigRational,
) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut worst: f64 = 0.0;
    for _ in 0..samples {
        let (a, b) = (rng.sample(), rng.sample());
        let got = target(a, b);
        if !got.is_finite() {
            continue;
        }
        let qa = BigRational::from_float(a).unwrap();
        let qb = BigRational::from_float(b).unwrap();
        worst = worst.max(error_in_ulps(got, &exact(&qa, &qb)));
    }
    worst
}

#[test]
fn correctly_rounded_addition_is_within_half_an_ulp() {
    let worst = max_error_ulps(20_000, |a, b| a + b, |x, y| x.clone() + y.clone());
    assert!(worst <= 0.5, "observed {worst} ulps");
}

#[test]
fn correctly_rounded_multiplication_is_within_half_an_ulp() {
    let worst = max_error_ulps(20_000, |a, b| a * b, |x, y| x.clone() * y.clone());
    assert!(worst <= 0.5, "observed {worst} ulps");
}

#[test]
fn an_f32_computation_shows_a_large_error() {
    // Only the sum is computed in f32, so the error is far above half an ulp.
    let worst = max_error_ulps(
        20_000,
        |a, b| f64::from((a as f32) + (b as f32)),
        |x, y| x.clone() + y.clone(),
    );
    assert!(worst > 1e6, "observed only {worst} ulps");
}

#[test]
fn exact_reference_is_independent_of_f64_rounding() {
    // 1 + 2^-60 is 1 in f64, but the exact reference keeps the 2^-60.
    let one = BigRational::from_integer(BigInt::from(1));
    let tiny = BigRational::from_float(2f64.powi(-60)).unwrap();
    let exact = one + tiny.clone();
    assert_eq!(error_in_ulps(1.0, &exact), tiny.to_f64_up() / ulp_of(1.0));
}
