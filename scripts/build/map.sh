#!/usr/bin/env bash

set -euo pipefail

cargo run --locked --release -p xtask --features build-map -- build-map \
    src/standard/shupai_map.rs \
    src/standard/zipai_map.rs \
    src/standard/wanzi_19_map.rs
