#!/bin/bash

cd "$(dirname "$0")" || exit 1

cargo build --release --target x86_64-unknown-linux-musl