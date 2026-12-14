//! arctangent approximation for a single-precision float.
//!
//! Method described at:
//! <https://ieeexplore.ieee.org/document/6375931>

use super::F32;
use core::f32::consts::FRAC_PI_2;

impl F32 {
    /// Approximates `atan(x)` in radians with a maximum error of `0.003`
    /// (`0.1620` degrees).
    ///
    /// Returns [`Self::NAN`] if the number is [`Self::NAN`].
    pub fn atan(self) -> Self {
        FRAC_PI_2 * self.atan_norm()
    }

    /// Approximates `atan(x)` normalized to the `[−1,1]` range with a maximum
    /// error of `0.1620` degrees.
    pub fn atan_norm(self) -> Self {
        const SIGN_MASK: u32 = 0x8000_0000;
        const B: f32 = 0.596_227;

        if self.0.is_nan() {
            return Self::NAN;
        }

        // Extract the sign bit
        let ux_s = SIGN_MASK & self.to_bits();
        let ax = self.abs().0;

        // Calculate the arctangent in the first quadrant.
        // Because f(r) = (B*r + r^2) / (1 + 2*B*r + r^2) satisfies f(r) + f(1/r) = 1
        // identically, reducing |x| > 1 to r = 1/|x| prevents x*x overflow for |x| >= 2^64.
        let atan_1q = if ax <= 1.0 {
            let bx = B * ax;
            let n = bx + ax * ax;
            n / (1.0 + bx + n)
        } else if ax.is_infinite() {
            1.0
        } else {
            let r = 1.0 / ax;
            let br = B * r;
            let n = br + r * r;
            1.0 - n / (1.0 + br + n)
        };

        // Restore the sign bit and convert to float
        Self::from_bits(ux_s | atan_1q.to_bits())
    }
}

#[cfg(test)]
mod tests {
    use super::F32;
    use core::f32::consts;

    /// 0.1620 degrees in radians
    const MAX_ERROR: f32 = 0.003;

    #[test]
    fn sanity_check() {
        // Arctangent test vectors - `(input, output)`
        let test_vectors: &[(f32, f32)] = &[
            (3.0_f32.sqrt() / 3.0, consts::FRAC_PI_6),
            (1.0, consts::FRAC_PI_4),
            (3.0_f32.sqrt(), consts::FRAC_PI_3),
            (-(3.0_f32.sqrt()) / 3.0, -consts::FRAC_PI_6),
            (-1.0, -consts::FRAC_PI_4),
            (-(3.0_f32.sqrt()), -consts::FRAC_PI_3),
            (
                f32::from_bits(0x4117_b403),
                f32::from_bits(0x4117_b403).atan(),
            ),
            (1e20, consts::FRAC_PI_2),
            (-1e20, -consts::FRAC_PI_2),
            (f32::MAX, consts::FRAC_PI_2),
            (f32::MIN, -consts::FRAC_PI_2),
            (f32::INFINITY, consts::FRAC_PI_2),
            (f32::NEG_INFINITY, -consts::FRAC_PI_2),
        ];

        for &(x, expected) in test_vectors {
            let actual = F32(x).atan().0;
            let delta = (actual - expected).abs();

            assert!(
                delta <= MAX_ERROR,
                "delta {} too large for {}: {} vs {}",
                delta,
                x,
                actual,
                expected
            );
        }
    }

    #[test]
    fn zero() {
        assert_eq!(F32::ZERO.atan(), F32::ZERO);
    }

    #[test]
    fn nan() {
        assert!(F32::NAN.atan().is_nan());
    }
}
