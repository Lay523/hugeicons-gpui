#!/bin/sh
# Keep Cargo from unifying the two backend features in one build.
set -eu
cd "$(dirname "$0")"
for package in demo-gpui demo-gpui-fast demo-gpui-kit; do
    cargo test --locked -p "$package"
done
