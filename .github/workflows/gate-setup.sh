#!/usr/bin/env bash
# Install the tools and Rust targets that the prerequisite block of tools/gate.sh requires.
# Downloads stay in this script so tools/gate.sh can stay offline.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/../.."
export DEBIAN_FRONTEND=noninteractive

sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy gnucobol gfortran cppcheck dotnet-sdk-10.0 openjdk-22-jdk-headless libffi-platypus-perl libperl-critic-perl libtest2-suite-perl perltidy python3-venv python3-pip r-base r-cran-testthat

rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown

sudo npm install --global typescript@5.9.3

python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 maturin==1.9.6

# Make the user-level tool folders visible to later steps.
if [ -n "${GITHUB_PATH:-}" ]; then
  echo "$HOME/.local/bin" >> "$GITHUB_PATH"
  echo "$(go env GOPATH)/bin" >> "$GITHUB_PATH"
fi
export PATH="$HOME/.local/bin:$(go env GOPATH)/bin:$PATH"

go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

# The gate builds with --offline, so fetch the crates of every Cargo.lock of the repository.
while IFS= read -r lock; do
  cargo fetch --locked --manifest-path "${lock%Cargo.lock}Cargo.toml"
done < <(find . -name Cargo.lock -not -path './target/*' -not -path './node_modules/*' | sort)
