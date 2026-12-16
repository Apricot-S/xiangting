#!/usr/bin/env bash

set -euo pipefail

cargo run --locked --release -p xtask -- build-merge-table src/standard/merge_table.rs
