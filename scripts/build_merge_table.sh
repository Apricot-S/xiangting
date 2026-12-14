#!/usr/bin/env bash

set -eu

cargo run --release -p xtask -- build-merge-table src/standard/merge_table.rs
