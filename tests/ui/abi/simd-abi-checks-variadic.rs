//! A vector passed to a C-variadic function needs the same target feature as a named argument.
//@ compile-flags: --crate-type=rlib --target=x86_64-unknown-linux-gnu
//@ add-minicore
//@ build-fail
//@ needs-llvm-components: x86
//@ ignore-backends: gcc
//@ dont-require-annotations: NOTE
#![feature(no_core)]
#![no_core]

extern crate minicore;
use minicore::simd::Simd;

unsafe extern "C" {
    fn sink(n: i32, ...);
}

pub unsafe fn pass_avx_vector(v: Simd<i64, 4>) {
    unsafe { sink(1, v) }
    //~^ ERROR: requires the `avx` target feature
}
