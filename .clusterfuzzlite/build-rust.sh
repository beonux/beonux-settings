#!/bin/bash
# The Rust targets with their kept inputs, for the second half of the Dockerfile. `-a` also finds a number that is
# too large.
set -euo pipefail
cd "$SRC/beonux-settings"
cargo fuzz build --fuzz-dir fuzz --release -a
mkdir -p /rust-targets
for fuzzer in $(cargo fuzz list --fuzz-dir fuzz); do
  cp "fuzz/target/x86_64-unknown-linux-gnu/release/$fuzzer" /rust-targets/
  zip -q -j "/rust-targets/${fuzzer}_seed_corpus.zip" "fuzz/corpus/$fuzzer/"*
done
