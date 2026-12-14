//! Fast approximation of `1/x`.
//!
//! Method described at: <https://bits.stephan-brumme.com/inverse.html>

use super::F32;

impl F32 {
    /// Fast approximation of the reciprocal (inverse) of a number, `1/x`.
    ///
    /// Assumes that the underlying data is in IEEE 754 format.
    #[doc(alias = "recip")]
    pub fn inv(self) -> Self {
        if self.0.is_nan() {
            return Self(f32::NAN);
        }

        let bits = self.0.to_bits();
        let sign = bits & 0x8000_0000;
        let mag = bits & 0x7fff_ffff;

        if mag == 0 {
            return Self(f32::from_bits(sign | 0x7f80_0000));
        }

        // Perform the bit manipulation on the magnitude so negative inputs work identically
        // to positive inputs (preserving sign), and large magnitudes / ±inf map to ±0.0.
        let inv_mag = 0x7f00_0000_u32.checked_sub(mag).unwrap_or(0);
        Self(f32::from_bits(sign | inv_mag))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::F32;

    /// Deviation from the actual value (8%)
    pub(crate) const MAX_ERROR: f32 = 0.08;

    #[test]
    fn sanity_check() {
        for x in 1..100 {
            let pos = F32(x as f32).inv();
            let neg = F32(-(x as f32)).inv();
            assert_eq!(neg.to_bits(), pos.to_bits() | 0x8000_0000);

            let expected = 1.0 / (x as f32);
            let allowed_delta = (x as f32) * MAX_ERROR;
            let actual_delta = (pos.0 - expected).abs();

            assert!(
                actual_delta <= allowed_delta,
                "delta {} too large for {}: {} vs {}",
                actual_delta,
                x,
                pos.0,
                expected
            );
        }
    }

    #[test]
    fn special_floats() {
        assert!(f32::NAN.to_bits() > 0x7f00_0000);

        assert_eq!(F32(0.0).inv(), F32(f32::INFINITY));
        assert_eq!(F32(-0.0).inv(), F32(f32::NEG_INFINITY));
        assert_eq!(F32(f32::from_bits(0x7f00_0001)).inv(), F32(0.0));
        assert_eq!(F32(f32::from_bits(0xff00_0001)).inv(), F32(-0.0));
        assert!(F32(f32::from_bits(0xff00_0001)).inv().is_sign_negative());
        assert!(F32(f32::NAN).inv().is_nan());
        assert_eq!(F32(f32::INFINITY).inv(), F32(0.0));
        assert_eq!(F32(f32::NEG_INFINITY).inv(), F32(-0.0));
        assert!(F32(f32::INFINITY).inv().is_sign_positive());
        assert!(F32(f32::NEG_INFINITY).inv().is_sign_negative());
    }
}
