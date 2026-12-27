//! Natural log (ln) approximation for a single-precision float.
//!
//! Uses IEEE-754 bit extraction to decompose `x = 2^e * m` with `m` centered in
//! `[sqrt(2)/2, sqrt(2))`, then evaluates `ln(1 + f) = f + f^2 * Q(f)` for
//! `f = m - 1` using an Estrin-paired minimax polynomial. Handles all inputs:
//! `NaN` for negative numbers and `NaN`, `-inf` for `±0.0`, `+inf` for `+inf`,
//! and full subnormal support without floating-point divisions.

use super::{F32, MANTISSA_BITS, MANTISSA_MASK};
use core::f32::consts::LN_2;

/// Bit pattern of the smallest positive normal `f32` (`2^-126`).
const MIN_POSITIVE_BITS: u32 = 0x0080_0000;

/// Width of the positive normal finite `f32` bit range (`0x7f80_0000 - 0x0080_0000`).
const NORMAL_POSITIVE_SPAN: u32 = 0x7f00_0000;

/// Bit pattern of `sqrt(2) / 2`, used to center the reduced mantissa in `[sqrt(2)/2, sqrt(2))`.
const SQRT_HALF_BITS: u32 = 0x3f35_04f3;

/// Exponent bias for positive subnormals: a subnormal equals `bits * 2^-149`.
const SUBNORMAL_EXPONENT_BIAS: i32 = -149;

// Degree-7 minimax polynomial `Q(f)` approximating `(ln(1 + f) - f) / f^2`
// on `[sqrt(2)/2 - 1, sqrt(2) - 1]`.
const C2: f32 = -0.499_999_9;
const C3: f32 = 0.333_339_5;
const C4: f32 = -0.250_017_55;
const C5: f32 = 0.199_620_72;
const C6: f32 = -0.165_705_08;
const C7: f32 = 0.149_179_73;
const C8: f32 = -0.143_075_24;
const C9: f32 = 0.087_348_5;

impl F32 {
    /// Approximates the natural logarithm of the number.
    #[inline]
    pub fn ln(self) -> Self {
        let mut bits = self.to_bits();
        let mut exp_adjust = 0_i32;

        // Partition all 2^32 IEEE-754 bit patterns with one unsigned range check:
        // positive normal finite values fall straight through without taking the branch.
        if bits.wrapping_sub(MIN_POSITIVE_BITS) >= NORMAL_POSITIVE_SPAN {
            if self.0 <= 0.0 {
                return if self.0 == 0.0 {
                    Self::NEG_INFINITY
                } else {
                    Self::NAN
                };
            }
            if !self.0.is_finite() {
                return self;
            }
            // A positive subnormal is its integer significand times 2^-149.
            bits = (bits as f32).to_bits();
            exp_adjust = SUBNORMAL_EXPONENT_BIAS;
        }

        // Decompose `x = 2^e * m` with `m` in `[sqrt(2)/2, sqrt(2))` using integer arithmetic.
        let tmp = bits.wrapping_sub(SQRT_HALF_BITS);
        let e = ((tmp as i32) >> MANTISSA_BITS) + exp_adjust;
        let m = f32::from_bits((tmp & MANTISSA_MASK).wrapping_add(SQRT_HALF_BITS));

        let f = m - 1.0;
        let f2 = f * f;
        let f4 = f2 * f2;

        // Evaluate `Q(f)` via Estrin pairing to shorten the dependency chain.
        let q_lo = (C2 + C3 * f) + f2 * (C4 + C5 * f);
        let q_hi = (C6 + C7 * f) + f2 * (C8 + C9 * f);
        let q = q_lo + f4 * q_hi;

        Self((e as f32) * LN_2 + (f + f2 * q))
    }
}

#[cfg(test)]
mod tests {
    use super::F32;

    pub(crate) const MAX_ERROR: f32 = 0.001;

    /// ln(x) test vectors - `(input, output)`
    pub(crate) const TEST_VECTORS: &[(f32, f32)] = &[
        (1e-20, -46.0517),
        (1e-19, -43.749115),
        (1e-18, -41.446533),
        (1e-17, -39.143948),
        (1e-16, -36.841362),
        (1e-15, -34.538776),
        (1e-14, -32.23619),
        (1e-13, -29.933607),
        (1e-12, -27.631021),
        (1e-11, -25.328436),
        (1e-10, -23.02585),
        (1e-09, -20.723267),
        (1e-08, -18.420681),
        (1e-07, -16.118095),
        (1e-06, -13.815511),
        (1e-05, -11.512925),
        (1e-04, -9.2103405),
        (0.001, -6.9077554),
        (0.01, -4.6051702),
        (0.1, -2.3025851),
        (0.5, -0.6931472),
        (0.75, -0.2876821),
        (0.9, -0.1053605),
        (10.0, 2.3025851),
        (100.0, 4.6051702),
        (1000.0, 6.9077554),
        (10000.0, 9.2103405),
        (100000.0, 11.512925),
        (1000000.0, 13.815511),
        (10000000.0, 16.118095),
        (100000000.0, 18.420681),
        (1000000000.0, 20.723267),
        (10000000000.0, 23.02585),
        (100000000000.0, 25.328436),
        (1000000000000.0, 27.631021),
        (10000000000000.0, 29.933607),
        (100000000000000.0, 32.23619),
        (1000000000000000.0, 34.538776),
        (1e+16, 36.841362),
        (1e+17, 39.143948),
        (1e+18, 41.446533),
        (1e+19, 43.749115),
    ];

    fn ulp_distance(a: f32, b: f32) -> u32 {
        let ab = a.to_bits();
        let bb = b.to_bits();
        if ab == bb {
            0
        } else if a.is_sign_positive() == b.is_sign_positive() {
            ab.abs_diff(bb)
        } else {
            (ab & 0x7fff_ffff) + (bb & 0x7fff_ffff)
        }
    }

    #[test]
    fn special_values() {
        assert!(F32(-1.0).ln().is_nan());
        assert!(F32(-1e-40).ln().is_nan());
        assert!(F32::from_bits(0x8000_0001).ln().is_nan());
        assert!(F32(-f32::MIN_POSITIVE).ln().is_nan());
        assert!(F32(-f32::MAX).ln().is_nan());
        assert!(F32(f32::NEG_INFINITY).ln().is_nan());
        assert!(F32::NAN.ln().is_nan());
        assert!(F32::from_bits(0xffc0_0000).ln().is_nan());
        assert!(F32::from_bits(0x7f80_0001).ln().is_nan());
        assert_eq!(F32(0.0).ln(), F32::NEG_INFINITY);
        assert_eq!(F32(-0.0).ln(), F32::NEG_INFINITY);
        assert_eq!(F32::INFINITY.ln(), F32::INFINITY);
        assert_eq!(F32::ONE.ln().to_bits(), 0);
    }

    #[test]
    fn subnormals() {
        // 2^-128, where `1/x` first overflows, its neighbours, and the smallest and largest
        // subnormals
        for &bits in &[
            0x0020_0000_u32,
            0x001f_ffff,
            0x0020_0001,
            0x0000_0001,
            0x007f_ffff,
        ] {
            let x = f32::from_bits(bits);
            let expected = (bits as f32).ln() - 149.0 * core::f32::consts::LN_2;
            let ln_x = F32(x).ln().0;
            let relative_error = (ln_x - expected).abs() / expected.abs();

            assert!(
                relative_error <= MAX_ERROR,
                "relative_error {} too large: ln({:e}) reads {} vs {}",
                relative_error,
                x,
                ln_x,
                expected
            );
        }
    }

    #[test]
    fn near_one_and_range_boundaries() {
        let bit_patterns = [
            // Around 1.0 (including 1.0 - eps/2 and 1.0 + eps)
            0x3f7f_fffe_u32,
            0x3f7f_ffff,
            0x3f80_0000,
            0x3f80_0001,
            0x3f80_0002,
            // Around sqrt(2)/2 wrap boundary
            0x3f35_04f1,
            0x3f35_04f2,
            0x3f35_04f3,
            0x3f35_04f4,
            0x3f35_04f5,
            // Around sqrt(2) wrap boundary
            0x3fb5_04f1,
            0x3fb5_04f2,
            0x3fb5_04f3,
            0x3fb5_04f4,
            0x3fb5_04f5,
            // Subnormal/normal boundary and f32::MAX
            0x0000_0001,
            0x0000_0002,
            0x007f_fffe,
            0x007f_ffff,
            0x0080_0000,
            0x0080_0001,
            0x7f7f_fffe,
            0x7f7f_ffff,
        ];
        for &bits in &bit_patterns {
            let x = f32::from_bits(bits);
            let actual = F32(x).ln().0;
            let reference = f64::from(x).ln() as f32;
            let ulp = ulp_distance(actual, reference);
            assert!(
                ulp <= 1,
                "ulp {} > 1 for bits {:#010x} ({:e}): actual {} vs ref {}",
                ulp,
                bits,
                x,
                actual,
                reference
            );
        }
    }

    #[test]
    fn powers_of_two_and_exponent_sweep() {
        for k in -149..=127_i32 {
            let bits = if k < -126 {
                1_u32 << (k + 149)
            } else {
                ((k + 127) as u32) << 23
            };
            let x = f32::from_bits(bits);
            let actual = F32(x).ln().0;
            let reference = f64::from(x).ln() as f32;
            let ulp = ulp_distance(actual, reference);
            assert!(
                ulp <= 1,
                "ulp {} > 1 for 2^{}: actual {} vs ref {}",
                ulp,
                k,
                actual,
                reference
            );
        }

        let fracs = [
            0x0000_0001_u32,
            0x0012_3456,
            0x0035_04f2,
            0x0035_04f3,
            0x0040_0000,
            0x006a_a09e,
            0x007f_ffff,
        ];
        for exp in 0..255_u32 {
            for &frac in &fracs {
                let x = f32::from_bits((exp << 23) | frac);
                let actual = F32(x).ln().0;
                let reference = f64::from(x).ln() as f32;
                let ulp = ulp_distance(actual, reference);
                assert!(
                    ulp <= 1,
                    "ulp {} > 1 for exp={} frac={:#08x} ({:e}): actual {} vs ref {}",
                    ulp,
                    exp,
                    frac,
                    x,
                    actual,
                    reference
                );
            }
        }
    }

    #[test]
    fn sanity_check() {
        assert_eq!(F32::ONE.ln(), F32::ZERO);
        for &(x, expected) in TEST_VECTORS {
            let ln_x = F32(x).ln();
            let relative_error = (ln_x - expected).abs() / expected.abs();

            assert!(
                relative_error <= MAX_ERROR,
                "relative_error {} too large: {} vs {}",
                relative_error,
                ln_x,
                expected
            );
        }
    }
}
