//! A target whose spec names the soft float ABI may enable FP and vector features in a function,
//! but cannot pass a vector by value to or from a C function: it would be split into
//! general-purpose registers, which no C compiler does.
//@ add-minicore
//@ revisions: x86_64 aarch64
//@ [x86_64] compile-flags: --target={{src-base}}/abi/x86_64-soft-float-abi.json
//@ [x86_64] needs-llvm-components: x86
//@ [aarch64] compile-flags: --target={{src-base}}/abi/aarch64-soft-float-abi.json
//@ [aarch64] needs-llvm-components: aarch64
//@ compile-flags: -Zunstable-options --crate-type=rlib
//@ min-llvm-version: 24
//@ build-fail
//@ ignore-backends: gcc
// ignore-tidy-target-specific-tests
#![no_core]
#![feature(no_core)]

extern crate minicore;
use minicore::simd::Simd;

#[cfg_attr(x86_64, target_feature(enable = "avx2"))]
#[cfg_attr(aarch64, target_feature(enable = "neon"))]
pub fn uses_vector_unit(x: f64) -> f64 {
    x
}

pub extern "C" fn pass_by_vec(_: Simd<i32, 4>) {}
//~^ ERROR: this function definition uses SIMD vector type `Simd<i32, 4>` which is not currently supported with the chosen ABI

unsafe extern "C" {
    fn sink(n: i32, ...);
}

pub unsafe fn pass_vec_variadic(v: Simd<i32, 4>) {
    unsafe { sink(1, v) }
    //~^ ERROR: this function call uses SIMD vector type `Simd<i32, 4>` which is not currently supported with the chosen ABI
}

pub fn call_vec_ptr(f: extern "C" fn(Simd<i32, 4>), v: Simd<i32, 4>) {
    f(v)
    //~^ ERROR: this function call uses SIMD vector type `Simd<i32, 4>` which is not currently supported with the chosen ABI
}
