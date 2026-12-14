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
	path := filepath.Join("..", "..", filepath.FromSlash(rel))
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
