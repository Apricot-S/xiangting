#!/usr/bin/env bash

set -euo pipefail

cargo run --locked --release -p xtask -- build-table \
    src/standard/shupai_table.rs \
    src/standard/zipai_table.rs
