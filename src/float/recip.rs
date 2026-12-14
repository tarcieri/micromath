//! Takes the reciprocal (inverse) of a number, `1/x`.

use super::F32;

impl F32 {
    /// Returns the reciprocal (inverse) of a number, `1/x`.
    pub fn recip(self) -> Self {
        if self.0.is_nan() {
            return Self::NAN;
        }

        let bits = self.0.to_bits();
        let sign = bits & 0x8000_0000;
        let mag = bits & 0x7fff_ffff;

        if mag == 0 {
            return Self::from_bits(sign | 0x7f80_0000);
        }
        if mag == 0x7f80_0000 {
            return Self::from_bits(sign);
        }

        // Prescale very large magnitudes (mag >= 0x7e80_0000) to avoid low-precision subnormal
        // initial guesses and wraparound at 0x7ef1_27ea, and prescale subnormal inputs
        // (mag < 0x0080_0000) into the normal range.
        let (x, post_scale) = if mag >= 0x7e80_0000 {
            (f32::from_bits(mag) * 0.25, 0.25_f32)
        } else if mag < 0x0080_0000 {
            (f32::from_bits(mag) * 16_777_216.0_f32, 16_777_216.0_f32)
        } else {
            (f32::from_bits(mag), 1.0_f32)
        };

        let mut v = f32::from_bits(0x7EF1_27EAu32 - x.to_bits());
        let w = x * v;

        // v *= 2.0 - w;
        // v *= 4.0 + w * (-6.0 + w * (4.0 - w));
        v *=
            8.0 + w * (-28.0 + w * (56.0 + w * (-70.0 + w * (56.0 + w * (-28.0 + w * (8.0 - w))))));
        v *= post_scale;

        Self::from_bits(sign | v.to_bits())
    }
}

#[cfg(test)]
mod tests {
    use super::F32;

    pub(crate) const MAX_ERROR: f32 = 1e-5;

    pub(crate) const TEST_VECTORS: &[(f32, f32)] = &[
        (0.00001, 100000.0),
        (1.0, 1.0),
        (2.0, 0.5),
        (0.25, 4.0),
        (-0.5, -2.0),
        (core::f32::consts::PI, 1.0 / core::f32::consts::PI),
    ];

    #[test]
    fn sanity_check() {
        assert_eq!(F32(0.0).recip(), F32(f32::INFINITY));
        assert_eq!(F32(-0.0).recip(), F32(f32::NEG_INFINITY));
        assert_eq!(F32(f32::INFINITY).recip(), F32(0.0));
        assert!(F32(f32::INFINITY).recip().is_sign_positive());
        assert_eq!(F32(f32::NEG_INFINITY).recip(), F32(-0.0));
        assert!(F32(f32::NEG_INFINITY).recip().is_sign_negative());
        assert!(F32::NAN.recip().is_nan());

        // Large magnitudes where 0x7ef1_27ea - bits previously produced subnormal degradation
        // (mag >= 0x7e80_0000) or wrapped into NaN/wrong-sign inf (mag >= 0x7ef1_27ea)
        for bits in [
            0x7e80_0000u32,
            0x7ec0_0000u32,
            0x7ef0_0000u32,
            0x7ef1_27e9u32,
            0x7ef1_27eau32,
            0x7ef1_27ebu32,
            0x7f71_27eau32,
            0x7f7f_ffffu32,
        ] {
            for sign in [0u32, 0x8000_0000u32] {
                let x = f32::from_bits(sign | bits);
                let got = F32(x).recip();
                let expected = F32(1.0_f32 / x);
                assert!(
                    got.0.is_finite(),
                    "recip({:e}) returned non-finite {}",
                    x,
                    got.0
                );
                assert_eq!(got.is_sign_negative(), x.is_sign_negative());
                let rel = (got - expected).abs().0 / expected.abs().0;
                assert!(
                    rel <= MAX_ERROR,
                    "recip({:e}) rel err {} too large: {} vs {}",
                    x,
                    rel,
                    got.0,
                    expected.0
                );
            }
        }

        // Subnormal inputs: finite reciprocals above the 2^-128 overflow threshold and ±inf below
        for bits in [0x0021_0000u32, 0x0040_0000u32, 0x007f_ffffu32] {
            for sign in [0u32, 0x8000_0000u32] {
                let x = f32::from_bits(sign | bits);
                let got = F32(x).recip();
                let expected = F32(1.0_f32 / x);
                assert!(got.0.is_finite());
                assert_eq!(got.is_sign_negative(), x.is_sign_negative());
                let rel = (got - expected).abs().0 / expected.abs().0;
                assert!(
                    rel <= MAX_ERROR,
                    "recip({:e}) subnormal rel err {} too large: {} vs {}",
                    x,
                    rel,
                    got.0,
                    expected.0
                );
            }
        }
        for bits in [0x0000_0001u32, 0x0010_0000u32] {
            assert_eq!(F32(f32::from_bits(bits)).recip(), F32(f32::INFINITY));
            assert_eq!(
                F32(f32::from_bits(0x8000_0000 | bits)).recip(),
                F32(f32::NEG_INFINITY)
            );
        }

        for &(x, expected) in TEST_VECTORS {
            let recip_x = F32(x).recip();
            let relative_error = (recip_x - expected).abs().0 / F32(expected).abs().0;

            assert!(
                relative_error <= MAX_ERROR,
                "relative_error {} too large for input {} : {} vs {}",
                relative_error,
                x,
                recip_x,
                expected
            );
        }
    }
}
