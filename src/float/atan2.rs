//! Four quadrant arctangent approximation for a single-precision float.
//!
//! Method described at: <https://ieeexplore.ieee.org/document/6375931>

use super::F32;
use core::f32::consts::PI;

impl F32 {
    /// Approximates the four quadrant arctangent of `self` (`y`) and
    /// `rhs` (`x`) in radians with a maximum error of `0.003` (`0.1620` degrees).
    ///
    /// - `x = 0`, `y = 0`: `0`
    /// - `x >= 0`: `arctan(y/x)` -> `[-pi/2, pi/2]`
    /// - `y >= 0`: `arctan(y/x) + pi` -> `(pi/2, pi]`
    /// - `y < 0`: `arctan(y/x) - pi` -> `(-pi, -pi/2)`
    pub fn atan2(self, rhs: Self) -> Self {
        let n = self.atan2_norm(rhs);
        PI / 2.0 * if n > 2.0 { n - 4.0 } else { n }
    }

    /// Approximates `atan2(y,x)` normalized to the `[0, 4)` range with a maximum
    /// error of `0.1620` degrees.
    pub(crate) fn atan2_norm(self, rhs: Self) -> Self {
        const SIGN_MASK: u32 = 0x8000_0000;
        const B: f32 = 0.596_227;

        let y = self;
        let x = rhs;

        if y.0.is_nan() || x.0.is_nan() {
            return Self::NAN;
        }

        let ay = y.abs().0;
        let ax = x.abs().0;
        if ax == 0.0 && ay == 0.0 {
            return Self(0.0);
        }

        // Extract sign bits from floating point values
        let ux_s = SIGN_MASK & x.to_bits();
        let uy_s = SIGN_MASK & y.to_bits();

        // Determine quadrant offset
        let q = ((!ux_s & uy_s) >> 29 | ux_s >> 30) as f32;

        // Calculate arctangent in the first quadrant via scale-free ratio r in [0, 1]
        // (using exact identity f(r) + f(1/r) = 1) to avoid x*x/y*y underflow & overflow.
        let atan_1q = if ax.is_infinite() && ay.is_infinite() {
            0.5
        } else if ay <= ax {
            let r = ay / ax;
            let br = B * r;
            let n = br + r * r;
            n / (1.0 + br + n)
        } else {
            let r = ax / ay;
            let br = B * r;
            let n = br + r * r;
            1.0 - n / (1.0 + br + n)
        };

        // Translate it to the proper quadrant
        let uatan_2q = (ux_s ^ uy_s) | atan_1q.to_bits();
        Self(q) + Self::from_bits(uatan_2q)
    }
}

#[cfg(test)]
mod tests {
    use super::F32;
    use core::f32::consts::{FRAC_PI_4, PI};

    /// 0.1620 degrees in radians
    const MAX_ERROR: f32 = 0.003;

    #[test]
    fn sanity_check() {
        let test_vectors: &[(f32, f32, f32)] = &[
            (0.0, 0.0, 0.0),
            (0.0, 1.0, 0.0),
            (0.0, -1.0, PI),
            (3.0, 2.0, (3.0f32 / 2.0).atan()),
            (2.0, -1.0, (2.0f32 / -1.0).atan() + PI),
            (-2.0, -1.0, (-2.0f32 / -1.0).atan() - PI),
            // Previously underflowed (0/0 = NaN), returned 0.0 (45 deg error), or overflowed (inf/inf = NaN)
            (
                f32::from_bits(0x1a00_0000),
                f32::from_bits(0x1a00_0000),
                FRAC_PI_4,
            ),
            (
                f32::from_bits(0x0000_0001),
                f32::from_bits(0x0000_0001),
                FRAC_PI_4,
            ),
            (
                f32::from_bits(0x5f0f_4703),
                f32::from_bits(0x5f0f_4703),
                FRAC_PI_4,
            ),
            (
                f32::from_bits(0x5f4a_9ff4),
                f32::from_bits(0x5f4a_9ff4),
                FRAC_PI_4,
            ),
            (f32::MAX, f32::MAX, FRAC_PI_4),
            (f32::INFINITY, f32::INFINITY, FRAC_PI_4),
            (f32::INFINITY, f32::NEG_INFINITY, 3.0 * FRAC_PI_4),
            (f32::NEG_INFINITY, f32::INFINITY, -FRAC_PI_4),
            (f32::NEG_INFINITY, f32::NEG_INFINITY, -3.0 * FRAC_PI_4),
        ];

        for &(y, x, expected) in test_vectors {
            let actual = F32(y).atan2(F32(x)).0;
            let delta = (actual - expected).abs();

            assert!(
                delta <= MAX_ERROR,
                "delta {} too large for atan2({}, {}): {} vs {}",
                delta,
                y,
                x,
                actual,
                expected
            );
        }

        assert!(F32::NAN.atan2(F32(1.0)).is_nan());
        assert!(F32(1.0).atan2(F32::NAN).is_nan());
    }
}
