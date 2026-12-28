//! Floating point whole number for a single-precision float.

use super::{F32, MANTISSA_BITS, MANTISSA_MASK};

impl F32 {
    /// Returns the integer part of a number.
    pub fn trunc(self) -> Self {
        let x_bits = self.to_bits();
        let exponent = self.extract_exponent_value();

        // exponent is negative, there is no whole number, just return zero
        if exponent < 0 {
            return F32::ZERO.copysign(self);
        }

        // no fraction bits are left at 2^23 and above. This also returns
        // infinities and NaNs unchanged.
        if exponent >= MANTISSA_BITS as i32 {
            return self;
        }

        Self::from_bits(x_bits & !(MANTISSA_MASK >> exponent))
    }
}

#[cfg(test)]
mod tests {
    use super::F32;

    #[test]
    fn sanity_check() {
        assert_eq!(F32(-1.1).trunc(), F32(-1.0));
        assert_eq!(F32(-0.1).trunc(), F32(-0.0));
        assert_eq!(F32(0.0).trunc(), F32(0.0));
        assert_eq!(F32(1.0).trunc(), F32(1.0));
        assert_eq!(F32(1.1).trunc(), F32(1.0));
        assert_eq!(F32(2.9).trunc(), F32(2.0));

        assert_eq!(F32(-100_000_000.13425345345).trunc(), F32(-100_000_000.0));
        assert_eq!(F32(100_000_000.13425345345).trunc(), F32(100_000_000.0));
    }

    #[test]
    fn large_and_non_finite() {
        // the lowest exponents at which the old shift amount wrapped around
        for x in [8_388_609.0, 6_442_450_944.0, -1.211_536_4e12, f32::MAX] {
            assert_eq!(F32(x).trunc(), F32(x));
        }
        assert_eq!(F32::INFINITY.trunc(), F32::INFINITY);
        assert_eq!(F32::NEG_INFINITY.trunc(), F32::NEG_INFINITY);
        assert!(F32::NAN.trunc().is_nan());
    }
}
