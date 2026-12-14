//! Inverse square root approximation function for a single-precision float.
//!
//! Method described at: <https://bits.stephan-brumme.com/invSquareRoot.html>

use super::F32;

impl F32 {
    /// Approximate inverse square root with an average deviation of ~5%.
    ///
    /// Returns [`Self::NAN`] if `self` is negative or [`Self::NAN`].
    pub fn invsqrt(self) -> Self {
        if self.0.is_nan() || self.0 < 0.0 {
            return Self::NAN;
        }
        if self.0 == 0.0 {
            return Self::from_bits((self.to_bits() & 0x8000_0000) | 0x7f80_0000);
        }
        if self.0.is_infinite() {
            return Self::ZERO;
        }
        Self::from_bits(0x5f37_5a86 - (self.to_bits() >> 1))
    }
}

#[cfg(test)]
mod tests {
    use super::F32;
    use crate::float::sqrt::tests::TEST_VECTORS;

    /// Deviation from the actual value (5%)
    const MAX_ERROR: f32 = 0.05;

    #[test]
    fn sanity_check() {
        for (x, expected) in TEST_VECTORS {
            // The tests vectors are for sqrt(x), so invert the expected value
            let expected = 1.0 / expected;

            let invsqrt_x = F32(*x).invsqrt().0;
            let allowed_delta = x * MAX_ERROR;
            let actual_delta = (invsqrt_x - expected).abs();

            assert!(
                actual_delta <= allowed_delta,
                "delta {} too large: {} vs {}",
                actual_delta,
                invsqrt_x,
                expected
            );
        }
    }

    #[test]
    fn special_values() {
        assert!(F32(-1.0).invsqrt().is_nan());
        assert!(F32(-0.1).invsqrt().is_nan());
        assert!(F32(f32::NEG_INFINITY).invsqrt().is_nan());
        assert!(F32::NAN.invsqrt().is_nan());
        assert_eq!(F32(0.0).invsqrt(), F32(f32::INFINITY));
        assert_eq!(F32(-0.0).invsqrt(), F32(f32::NEG_INFINITY));
        assert_eq!(F32(f32::INFINITY).invsqrt(), F32(0.0));
    }
}
