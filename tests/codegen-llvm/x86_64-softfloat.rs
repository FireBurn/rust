//! On a softfloat x86-64 target floating-point data is classified like integer data, so it never
//! competes for SSE registers it would not be passed in.
//@ add-minicore
//@ compile-flags: --target x86_64-unknown-none -Copt-level=3 -Zmerge-functions=disabled
//@ needs-llvm-components: x86
#![crate_type = "lib"]
#![feature(no_core, lang_items)]
#![no_core]

extern crate minicore;
use minicore::*;

#[repr(C)]
pub struct PairF32 {
    a: f32,
    b: f32,
}

#[repr(C)]
pub struct PairU64 {
    a: u64,
    b: u64,
}

// CHECK: i64 @pass_pair_f32(i64 {{[^,]*}}, i64 {{[^,]*}})
#[no_mangle]
extern "C" fn pass_pair_f32(p: PairF32, _tag: u64) -> PairF32 {
    p
}

// Five doubles take five of the six integer registers, so the pair no longer fits.
// CHECK: void @pair_after_five_doubles(double {{[^,]*}}, double {{[^,]*}}, double {{[^,]*}}, double {{[^,]*}}, double {{[^,]*}}, ptr {{.*}}byval([16 x i8])
#[no_mangle]
extern "C" fn pair_after_five_doubles(_: f64, _: f64, _: f64, _: f64, _: f64, _p: PairU64) {}
