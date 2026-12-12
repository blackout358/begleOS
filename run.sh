#!/bin/bash

cd kernel || exit
cargo build --release || exit
cd .. || exit

cp kernel/target/x86_64-unknown-none/release/kernel esp/kernel-x86_64


./boot_qemu.sh
