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
			cmd := exec.Command("go", "test", "-count=1", "-run=^TestRepositoryMissingPaths$", "-v", ".")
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

// Given fixture copies, when the gate compares them, then a changed copy fails with both paths.
func TestGateFixtureCopies(t *testing.T) {
	gate := string(repoFile(t, "tools/gate.sh"))
	_, after, ok := strings.Cut(gate, "for copy in go/testdata/fixtures/*; do\n")
	if !ok {
		t.Fatal("missing fixture copy check")
	}
	body, _, ok := strings.Cut(after, "\ndone\n")
	if !ok {
		t.Fatal("unterminated fixture copy check")
	}
	check := "fail() { printf '%s\\n' \"$*\" >&2; exit 1; }\nfor copy in go/testdata/fixtures/*; do\n" + body + "\ndone\n"
	dir := t.TempDir()
	root, err := os.OpenRoot(dir)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		if cerr := root.Close(); cerr != nil {
			t.Error(cerr)
		}
	})
	original, copyPath := "tests/fixtures/records.tsv", "go/testdata/fixtures/records.tsv"
	data, err := os.ReadFile("testdata/fixtures/records.tsv")
	if err != nil {
		t.Fatal(err)
	}
	for _, rel := range []string{original, copyPath} {
		path := filepath.Join(dir, filepath.FromSlash(rel))
		if err := os.MkdirAll(filepath.Dir(path), 0o750); err != nil {
			t.Fatal(err)
		}
		repoWrite(t, root, rel, data)
	}
	for _, changed := range []bool{false, true} {
		if changed {
			repoWrite(t, root, copyPath, data[:len(data)-1])
		}
		cmd := exec.Command("bash", "-s")
		cmd.Stdin = strings.NewReader(check)
		cmd.Dir = dir
		out, err := cmd.CombinedOutput()
		if (err != nil) != changed || (changed && (!strings.Contains(string(out), original) || !strings.Contains(string(out), copyPath))) {
			t.Fatalf("changed=%t: %v\n%s", changed, err, out)
		}
	}
}

// repoWrite confines temporary test files to their opened root.
func repoWrite(t *testing.T, root *os.Root, path string, data []byte) {
	t.Helper()
	file, err := root.OpenFile(path, os.O_WRONLY|os.O_CREATE|os.O_TRUNC, 0o600)
	if err != nil {
		t.Fatal(err)
	}
	_, writeErr := file.Write(data)
	closeErr := file.Close()
	if writeErr != nil || closeErr != nil {
		t.Fatal(writeErr, closeErr)
	}
}
