//@ revisions: align8 align12 align4 aarch64
//@ [align8] needs-llvm-components: x86
//@ [align8] compile-flags: --target x86_64-unknown-linux-gnu -Zstack-alignment=8
//@ [align8] check-pass
//@ [align12] needs-llvm-components: x86
//@ [align12] compile-flags: --target x86_64-unknown-linux-gnu -Zstack-alignment=12
//@ [align12] check-fail
//@ [align4] needs-llvm-components: x86
//@ [align4] compile-flags: --target x86_64-unknown-linux-gnu -Zstack-alignment=4
//@ [align4] check-fail
//@ [aarch64] needs-llvm-components: aarch64
//@ [aarch64] compile-flags: --target aarch64-unknown-linux-gnu -Zstack-alignment=16
//@ [aarch64] check-fail

#![feature(no_core)]
#![no_core]
#![no_main]

//[align12]~? ERROR `-Zstack-alignment=12` must be a power of two of at least 8
//[align4]~? ERROR `-Zstack-alignment=4` must be a power of two of at least 8
//[aarch64]~? ERROR `-Zstack-alignment` is only supported on x86 and x86_64
