#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${SYSROOT:-target/jammy}")
lib="$root/usr/lib/x86_64-linux-gnu"
test -f "$lib/libc.so" || { echo "Missing amd64 glibc development sysroot" >&2; exit 1; }
cargo rustc --release --locked --bin brt-randomcartoons -- -L "native=$lib" -L "native=$root/lib/x86_64-linux-gnu" -C "link-arg=--sysroot=$root" -C "link-arg=-B$lib/"
