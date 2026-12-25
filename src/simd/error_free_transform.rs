//! Directed rounding by error-free transformations, without changing the rounding mode.
//!
//! Let z be the exact result of an operation, and r be z rounded to nearest. The value of z
//! rounded upward is the next number larger than r if z - r > 0, and r otherwise.
//! The sign of z - r is determined exactly with additions and fused multiply-adds.
//! For multiplication and division, this includes the case where a finite z overflows to r = ±∞.

use super::*;

/// 2^-960.
///
/// The following values are multiples of 2^-1066, and thus are computed without rounding errors:
///
/// - x * y - p, where p is x * y rounded to nearest, if |p| ≥ 2^-960.
/// - x - q * y, where q is x / y rounded to nearest, if |x| ≥ 2^-960.
/// - x - s^2, where s is the square root of x rounded to nearest, if x ≥ 2^-960.
const EXACT_ERROR_MIN: f64 = 1.0261342003245941e-289;

pub(crate) fn add_ru(x: F64X2, y: F64X2) -> F64X2 {
    let s = add_rn(x, y);
    // If a finite sum overflows to -∞, `err` below is NaN, but the sum is rounded upward to
    // `f64::MIN`.
    if any(eq(s, splat(f64::NEG_INFINITY))) {
        return add_ru_fallback(x, y);
    }
    let t = sub_rn(s, x);
    let err = add_rn(sub_rn(x, sub_rn(s, t)), sub_rn(y, t)); // x + y - s
    round_up(s, gt(err, splat(0.0)))
}

pub(crate) fn div_ru(x: F64X2, y: F64X2) -> F64X2 {
    let q = div_rn(x, y);
    let zero = splat(0.0);
    let exact = ge(abs(x), splat(EXACT_ERROR_MIN));
    if !all(or(exact, eq(x, zero))) {
        return div_ru_fallback(x, y);
    }
    let rem = neg_mul_add_rn(q, y, x); // x - q * y
    let err = xor(rem, and(y, splat(-0.0))); // rem * sgn(y)
    round_up(q, gt(err, zero))
}

pub(crate) fn mul_ru(x: F64X2, y: F64X2) -> F64X2 {
    let p = mul_rn(x, y);
    let zero = splat(0.0);
    let exact = ge(abs(p), splat(EXACT_ERROR_MIN));
    if !all(or(exact, or(eq(x, zero), eq(y, zero)))) {
        return mul_ru_fallback(x, y);
    }
    let neg_err = neg_mul_add_rn(x, y, p); // p - x * y
    round_up(p, lt(neg_err, zero))
}

pub(crate) fn sqrt1_rd(x: f64) -> f64 {
    if x < EXACT_ERROR_MIN {
        return sqrt1_rd_fallback(x);
    }
    let s = x.sqrt();
    if s.mul_add(-s, x) < 0.0 {
        f64::from_bits(s.to_bits() - 1)
    } else {
        s
    }
}

pub(crate) fn sqrt1_ru(x: f64) -> f64 {
    if x < EXACT_ERROR_MIN {
        return sqrt1_ru_fallback(x);
    }
    let s = x.sqrt();
    if s.mul_add(-s, x) > 0.0 {
        f64::from_bits(s.to_bits() + 1)
    } else {
        s
    }
}

pub(crate) fn sub_ru(x: F64X2, y: F64X2) -> F64X2 {
    add_ru(x, neg(y))
}

/// Returns z rounded upward, where `r` is z rounded to nearest, and `mask` is the value of
/// z - r > 0.
fn round_up(r: F64X2, mask: F64X2) -> F64X2 {
    // -1 if r < 0, 1 otherwise. Unless r = -0.0, adding `step` to the bits of r gives
    // the next larger number.
    let step = or(lt(r, splat(0.0)), splat(f64::from_bits(1)));
    // If r = -0.0, then z ≤ 0, so `mask` is false, and `and(mask, step)` is 0.
    add_i64(r, and(mask, step))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_fallback() {
        let values = (0..=2047)
            .step_by(23)
            .chain([1, 62, 63, 64, 2045, 2046])
            .flat_map(|exp| {
                [0, 1, 0x5555555555555, 0xfffffffffffff]
                    .map(|frac: u64| f64::from_bits(exp << 52 | frac))
            })
            .collect::<Vec<_>>();
        let same = |x: f64, y: f64| x.to_bits() == y.to_bits() || x.is_nan() && y.is_nan();

        for &x in &values {
            assert!(same(sqrt1_rd(x), sqrt1_rd_fallback(x)), "√{x:e}");
            assert!(same(sqrt1_ru(x), sqrt1_ru_fallback(x)), "√{x:e}");

            for y in values.iter().flat_map(|&y| [y, -y]) {
                // Both elements have the same magnitude so that the fallback of one of them
                // does not hide an error in the other.
                let xs = constant(x, -x);
                let ys = splat(y);
                for (op, z, w) in [
                    ("+", add_ru(xs, ys), add_ru_fallback(xs, ys)),
                    ("-", sub_ru(xs, ys), add_ru_fallback(xs, neg(ys))),
                    ("*", mul_ru(xs, ys), mul_ru_fallback(xs, ys)),
                    ("/", div_ru(xs, ys), div_ru_fallback(xs, ys)),
                ] {
                    let [z0, z1] = extract(z);
                    let [w0, w1] = extract(w);
                    assert!(same(z0, w0) && same(z1, w1), "±{x:e} {op} {y:e}");
                }
            }
        }
    }
}
