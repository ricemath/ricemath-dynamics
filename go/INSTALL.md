# Install dynamics for Go

## Requirements

- Go 1.24 or newer. This is the `go` line of `go.mod`.
- No C compiler. The package is pure Go.
- No other module. The package uses the standard library only.

## Install

Run this command in your module:

```sh
go get ricemath.com/dynamics@latest
```

To use a fixed version, run:

```sh
go get ricemath.com/dynamics@v0.1.1
```

Import the package:

```go
import "ricemath.com/dynamics"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/dynamics"
)

func main() { fmt.Println(dynamics.Version) }
```

Run it with `go run .`. It prints the version.

## Direct access

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-dynamics
cd ricemath-dynamics/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The folder `cgo/` holds the cgo package. It builds with the tag `ricemath_capi`.
