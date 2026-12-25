use super::F64X2;
use std::arch::{asm, x86_64::*};

/// Adds the lanes as 64-bit integers.
pub(crate) fn add_i64(x: F64X2, y: F64X2) -> F64X2 {
    unsafe { _mm_castsi128_pd(_mm_add_epi64(_mm_castpd_si128(x), _mm_castpd_si128(y))) }
}

/// `div_rn([x0, x1], [y0, y1]) = [x0 / y0, x1 / y1]` rounded to nearest.
pub(crate) fn div_rn(x: F64X2, y: F64X2) -> F64X2 {
    unsafe { _mm_div_pd(x, y) }
}

/// `mul_rn([x0, x1], [y0, y1]) = [x0 * y0, x1 * y1]` rounded to nearest.
pub(crate) fn mul_rn(x: F64X2, y: F64X2) -> F64X2 {
    unsafe { _mm_mul_pd(x, y) }
}

/// Returns `z - x * y` rounded to nearest.
pub(crate) fn neg_mul_add_rn(x: F64X2, y: F64X2, z: F64X2) -> F64X2 {
    unsafe { _mm_fnmadd_pd(x, y, z) }
}

macro_rules! impl_op_round {
    ($t:ty, $f:ident ($x:ident $(,$y:ident)*), $inst:literal, rd) => {
        impl_op_round!($t, $f ($x $(,$y)*), $inst, "16256"); // _MM_ROUND_DOWN | _MM_MASK_MASK
    };

    ($t:ty, $f:ident ($x:ident $(,$y:ident)*), $inst:literal, ru) => {
        impl_op_round!($t, $f ($x $(,$y)*), $inst, "24448"); // _MM_ROUND_UP | _MM_MASK_MASK
    };

    ($t:ty, $f:ident ($x:ident $(,$y:ident)*), $inst:literal, $mxcsr:literal) => {
        pub(crate) fn $f(mut $x: $t, $($y: $t,)*) -> $t {
            unsafe {
                asm!(
                    "push {rax}", // Same as "sub rsp, 8", but does not modify flags.
                    "vstmxcsr [rsp]",
                    concat!("mov dword ptr [rsp + 4], ", $mxcsr),
                    "vldmxcsr [rsp + 4]",
                    $inst,
                    "vldmxcsr [rsp]",
                    "pop {rax}", // Same as "add rsp, 8", but does not modify flags.
                    $x = inout(xmm_reg) $x,
                    $($y = in(xmm_reg) $y,)*
                    rax = out(reg) _, // Any 64-bit general-purpose register.
                    options(pure, nomem, preserves_flags)
                );
            }
            $x
        }
    };
}

impl_op_round!(f64, sqrt1_rd_fallback(x), "vsqrtsd {x}, {x}, {x}", rd);
impl_op_round!(f64, sqrt1_ru_fallback(x), "vsqrtsd {x}, {x}, {x}", ru);
impl_op_round!(f64, sub1_ru(x, y), "vsubsd {x}, {x}, {y}", ru);
impl_op_round!(F64X2, add_ru_fallback(x, y), "vaddpd {x}, {x}, {y}", ru);
impl_op_round!(F64X2, mul_ru_fallback(x, y), "vmulpd {x}, {x}, {y}", ru);
impl_op_round!(F64X2, div_ru_fallback(x, y), "vdivpd {x}, {x}, {y}", ru);
impl_op_round!(F64X2, mul_add_ru(x, y, z), "vfmadd213pd {x}, {y}, {z}", ru);
