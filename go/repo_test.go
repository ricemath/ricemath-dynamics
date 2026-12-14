package dynamics

import (
	"errors"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// repoPath resolves a repository path from the module's parent directory.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	path := filepath.Join("..", filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if errors.Is(err, fs.ErrNotExist) && os.Getenv("RICEMATH_REPO_TESTS") != "1" {
			t.Skipf("%s: not in a clone of the repository", rel)
		}
		t.Fatalf("%s: %v", rel, err)
	}
	return path
}

func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return data
}

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := repoPath(t, rel)
	info, err := os.Stat(path)
	if err != nil || !info.IsDir() {
		t.Fatalf("%s: not a repository directory: %v", rel, err)
	}
	return os.DirFS(path)
}

// Given missing repository paths, when helpers run, then they skip or fail as configured.
func TestRepositoryMissingPaths(t *testing.T) {
	const missing = "tests/ricemath-absent-repository-test-path"
	if probe := os.Getenv("RICEMATH_REPO_PROBE"); probe != "" {
		if probe == "file" {
			repoFile(t, missing)
		} else {
			repoDir(t, missing)
		}
		t.Fatal("accepted a missing repository path")
	}
	for _, kind := range []string{"file", "dir"} {
		for _, strict := range []string{"0", "1"} {
			cmd := exec.Command(os.Args[0], "-test.run=^TestRepositoryMissingPaths$", "-test.v")
			cmd.Env = append(os.Environ(), "RICEMATH_REPO_PROBE="+kind, "RICEMATH_REPO_TESTS="+strict)
			out, err := cmd.CombinedOutput()
			text := string(out)
			if !strings.Contains(text, missing) || (err != nil) != (strict == "1") {
				t.Fatalf("%s strict=%s: %v\n%s", kind, strict, err, out)
			}
			if strict == "0" && (!strings.Contains(text, "--- SKIP:") || !strings.Contains(text, missing+": not in a clone of the repository")) {
				t.Fatalf("%s: missing skip diagnostic\n%s", kind, out)
			}
		}
	}
}
