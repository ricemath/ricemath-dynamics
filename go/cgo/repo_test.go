//go:build cgo && ricemath_capi

package dynamicscgo

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoDir resolves repository data from this package's module directory.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	module, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(module, "go.mod")); err == nil {
			break
		}
		parent := filepath.Dir(module)
		if parent == module {
			t.Fatalf("%s: cannot find go.mod", rel)
		}
		module = parent
	}
	path := filepath.Join(module, "..", filepath.FromSlash(rel))
	info, err := os.Stat(path)
	if err != nil {
		if errors.Is(err, fs.ErrNotExist) && os.Getenv("RICEMATH_REPO_TESTS") != "1" {
			t.Skipf("%s: not in a clone of the repository", rel)
		}
		t.Fatalf("%s: %v", rel, err)
	}
	if !info.IsDir() {
		t.Fatalf("%s: not a repository directory", rel)
	}
	return os.DirFS(path)
}
