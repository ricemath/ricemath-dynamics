#!/usr/bin/env bash
# Install the tools and Rust targets that the prerequisite block of tools/gate.sh requires.
# Downloads stay in this script so tools/gate.sh can stay offline.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/../.."
export DEBIAN_FRONTEND=noninteractive

sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy cppcheck libffi-platypus-perl libperl-critic-perl libtest2-suite-perl perltidy

rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown

sudo npm install --global typescript@5.9.3

python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0

go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

cargo fetch --locked
# The gate builds this manifest with --manifest-path as well as the workspace.
cargo fetch --locked --manifest-path capi/Cargo.toml
