#!/bin/sh
# Build on the target Alpine architecture with cargo, gcc and musl-dev.
set -eu
linkdir=$(mktemp -d)
trap 'rm -f "$linkdir/libgcc_s.a"; rmdir "$linkdir"' EXIT
archive=$(gcc -print-file-name=libgcc_eh.a)
test -f "$archive"
ln -s "$archive" "$linkdir/libgcc_s.a"
# Satisfy rustc's gcc_s unwind dependency from the build toolchain archive.
RUSTFLAGS="-C target-feature=-crt-static -L native=$linkdir" cargo build --release --locked --lib
