// Checks that `-Zstack-alignment` reaches LLVM as the `override-stack-alignment` module flag.
//
//@ add-minicore
//@ compile-flags: --target x86_64-unknown-linux-gnu -Zstack-alignment=8
//@ needs-llvm-components: x86

#![crate_type = "lib"]
#![feature(no_core)]
#![no_core]

extern crate minicore;

// CHECK: !{i32 1, !"override-stack-alignment", i32 8}
