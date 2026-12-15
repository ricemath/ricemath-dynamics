# Contributing to dynamics for Go

The Go code is a port. The behaviour comes from the Rust crate and from `spec/` in this repository. A change starts there. Then change the Go code to follow it.

## Test

- In `go/`, run `go test ./...`.
- For everything, run `tools/gate.sh` at the root. The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs the Go format and lint steps. The lint settings are in `.golangci.yml` in this folder. Do not add a lint exception.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures`. The gate checks that they are equal. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-dynamics/issues.
