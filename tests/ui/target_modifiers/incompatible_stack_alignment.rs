//@ aux-build:stack_alignment_8.rs
//@ compile-flags: --target x86_64-unknown-linux-gnu
//@ needs-llvm-components: x86

//@ revisions: allow_mismatch error_generated
//@[allow_mismatch] compile-flags: -Cunsafe-allow-abi-mismatch=stack-alignment
//@[allow_mismatch] check-pass

#![feature(no_core)]
#![crate_type = "rlib"]
#![no_core]

extern crate stack_alignment_8;

//[error_generated]~? ERROR mixing `-Zstack-alignment` will cause an ABI mismatch in crate `incompatible_stack_alignment`
