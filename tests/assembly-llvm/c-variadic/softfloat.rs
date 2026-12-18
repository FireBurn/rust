//@ add-minicore
//@ assembly-output: emit-asm
//@ revisions: x86_64 aarch64
//@ [x86_64] compile-flags: --target x86_64-unknown-none
//@ [x86_64] needs-llvm-components: x86
//@ [aarch64] compile-flags: --target aarch64-unknown-none-softfloat
//@ [aarch64] needs-llvm-components: aarch64
//@ compile-flags: -Copt-level=3
#![feature(no_core, lang_items, intrinsics, rustc_attrs)]
#![no_core]
#![crate_type = "lib"]

// A softfloat ABI passes `f64` in a general-purpose register, so `va_arg` reads it from the
// general-purpose register save area. The callee saves no FP/SIMD registers.

extern crate minicore;
use minicore::ffi::VaList;
use minicore::*;

#[unsafe(no_mangle)]
unsafe extern "C" fn read_f64(ap: &mut VaList<'_>) -> f64 {
    // CHECK-LABEL: read_f64:
    // x86_64: movl (%rdi), %ecx
    // x86_64-NEXT: cmpq $40, %rcx
    // x86_64-NOT: 4(%rdi)
    // aarch64: ldrsw x8, [x0, #24]
    // aarch64-NOT: [x0, #28]
    // CHECK: ret
    ap.next_arg()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn read_i64(ap: &mut VaList<'_>) -> i64 {
    // CHECK-LABEL: read_i64:
    // x86_64: movl (%rdi), %ecx
    // x86_64-NEXT: cmpq $40, %rcx
    // aarch64: ldrsw x8, [x0, #24]
    ap.next_arg()
}
