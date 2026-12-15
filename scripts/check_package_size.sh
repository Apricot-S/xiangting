#!/usr/bin/env bash

set -euo pipefail

readonly limit=9000000

if (( $# == 0 )); then
    echo "Usage: bash scripts/check_package_size.sh <package.crate>..." >&2
    exit 1
fi

for package in "$@"; do
    size=$(wc -c < "$package")
    echo "${package##*/}: $size bytes (limit $limit)"
    if (( size > limit )); then
        echo "Package exceeds the $limit-byte distribution budget" >&2
        exit 1
    fi
done
