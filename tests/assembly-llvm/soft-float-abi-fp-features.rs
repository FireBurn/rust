//! With the soft float ABI named in the target spec, floating-point values cross calls in
//! general-purpose registers even when a function enables FP or vector features for its own use.
//@ add-minicore
//@ assembly-output: emit-asm
//@ revisions: x86_64 aarch64
//@ [x86_64] compile-flags: --target={{src-base}}/../ui/abi/x86_64-soft-float-abi.json
//@ [x86_64] needs-llvm-components: x86
//@ [aarch64] compile-flags: --target={{src-base}}/../ui/abi/aarch64-soft-float-abi.json
//@ [aarch64] needs-llvm-components: aarch64
//@ compile-flags: -Zunstable-options -Copt-level=3 --crate-type=lib
//@ min-llvm-version: 24
// ignore-tidy-target-specific-tests
#![no_core]
#![feature(no_core)]

extern crate minicore;

// CHECK-LABEL: second_with_vector_unit:
#[unsafe(no_mangle)]
#[cfg_attr(x86_64, target_feature(enable = "avx2"))]
#[cfg_attr(aarch64, target_feature(enable = "neon"))]
pub extern "C" fn second_with_vector_unit(_a: f64, b: f64) -> f64 {
    // x86_64: movq %rsi, %rax
    // aarch64: mov x0, x1
    b
}

unsafe extern "C" {
    safe fn external(a: f64, b: f64) -> f64;
}

// CHECK-LABEL: call_with_vector_unit:
#[unsafe(no_mangle)]
#[cfg_attr(x86_64, target_feature(enable = "avx2"))]
#[cfg_attr(aarch64, target_feature(enable = "neon"))]
pub extern "C" fn call_with_vector_unit(a: f64) -> f64 {
    // x86_64: movq %rdi, %rsi
    // aarch64: mov x1, x0
    // CHECK: external
    external(a, a)
}
