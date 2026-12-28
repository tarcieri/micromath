//! Round a single-precision float.

use super::F32;

impl F32 {
    /// Returns the nearest integer to a number, rounding half-way cases away
    /// from zero.
    pub fn round(self) -> Self {
        // Adding 0.5 before truncating would itself round, both just below 0.5
        // and from 2^23 up. This subtraction is exact.
        let truncated = self.trunc();

        if (self - truncated).abs() >= Self(0.5) {
            truncated + Self::ONE.copysign(self)
        } else {
            truncated
        }
    }
}

#[cfg(test)]
mod tests {
    use super::F32;

    #[test]
    fn sanity_check() {
        assert_eq!(F32(0.0).round(), F32(0.0));
        assert_eq!(F32(-0.0).round(), F32(-0.0));

        assert_eq!(F32(0.49999).round(), F32(0.0));
        assert_eq!(F32(-0.49999).round(), F32(-0.0));

        assert_eq!(F32(0.5).round(), F32(1.0));
        assert_eq!(F32(-0.5).round(), F32(-1.0));

        assert_eq!(F32(9999.499).round(), F32(9999.0));
        assert_eq!(F32(-9999.499).round(), F32(-9999.0));

        assert_eq!(F32(9999.5).round(), F32(10000.0));
        assert_eq!(F32(-9999.5).round(), F32(-10000.0));
    }

    #[test]
    fn just_below_half() {
        // adding 0.5 to this value rounds up to 1.0
        assert_eq!(F32(0.499_999_97).round(), F32(0.0));
        assert_eq!(F32(-0.499_999_97).round().to_bits(), (-0.0_f32).to_bits());
    }

    #[test]
    fn large_and_non_finite() {
        for x in [8_388_609.0, 3.0e9, -3.0e9, 6_442_450_944.0, f32::MAX] {
            assert_eq!(F32(x).round(), F32(x));
        }
        assert_eq!(F32::NEG_INFINITY.round(), F32::NEG_INFINITY);
        assert!(F32::NAN.round().is_nan());
    }
}
