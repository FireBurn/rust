//! A target whose spec names the soft float ABI has no way to pass a scalable vector.
//@ add-minicore
//@ compile-flags: --target={{src-base}}/abi/aarch64-soft-float-abi.json
//@ compile-flags: -Zunstable-options --crate-type=rlib
//@ needs-llvm-components: aarch64
//@ min-llvm-version: 24
//@ build-fail
//@ ignore-backends: gcc
// ignore-tidy-target-specific-tests
#![feature(no_core, rustc_attrs)]
#![no_core]

extern crate minicore;
use minicore::*;

#[rustc_scalable_vector(4)]
#[allow(non_camel_case_types)]
pub struct svint32_t(i32);
impl Copy for svint32_t {}

#[target_feature(enable = "sve")]
pub fn pass_scalable(_: svint32_t) {}
//~^ ERROR: this function definition uses SIMD vector type `svint32_t` which is not currently supported with the chosen ABI
