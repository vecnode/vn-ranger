#!/usr/bin/env sh
# vn-ranger - build and open the window from a source folder.
#
# The binary is the workspace's; the data folder is created on first launch.
set -eu
cd "$(dirname "$0")/.."
cargo build --release -p vn-ranger
exec ./target/release/vn-ranger "$@"
