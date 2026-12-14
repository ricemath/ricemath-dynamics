package dynamics

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// readmeExample is a code block of a page, with the text block that follows it.
type readmeExample struct {
	code, printed string
}

var readmeBlock = regexp.MustCompile("(?s)```(go|perl)\n((?:(?:[^`]|`[^`]|``[^`])*))```\n\nPrints:\n\n```text\n(.*?)```")

// readmeExamples returns the blocks of one language that have a Prints block.
func readmeExamples(t *testing.T, page, lang string) []readmeExample {
	t.Helper()
	var out []readmeExample
	for _, m := range readmeBlock.FindAllStringSubmatch(docsRead(t, page), -1) {
		if m[1] == lang {
			out = append(out, readmeExample{code: m[2], printed: m[3]})
		}
	}
	return out
}

// readmeRun runs Go source in a temporary module that uses this checkout.
func readmeRun(t *testing.T, source string) string {
	t.Helper()
	here, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := "module example.com/docs\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-dynamics-rust/go v0.0.0\n\n" +
		"replace github.com/ricemath/ricemath-dynamics-rust/go => " + here + "\n"
	for name, text := range map[string]string{"go.mod": mod, "main.go": source} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOWORK=off", "GOTOOLCHAIN=local")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, out, source)
	}
	return string(out)
}

// Given the Go page, when each example runs, then its output equals the text printed under it.
func TestReadmeGoExamplesPrintTheShownOutput(t *testing.T) {
	examples := readmeExamples(t, "README.md", "go")
	if len(examples) < 25 {
		t.Fatalf("only %d examples with output in go/README.md", len(examples))
	}
	var body strings.Builder
	var calls strings.Builder
	body.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tdynamics \"github.com/ricemath/ricemath-dynamics-rust/go\"\n)\n\nvar _ = errors.Is\n\n")
	var bodies []int
	for i, e := range examples {
		if strings.HasPrefix(e.code, "package main") {
			if got := readmeRun(t, e.code); got != e.printed {
				t.Errorf("program %d printed %q; the page shows %q", i, got, e.printed)
			}
			continue
		}
		bodies = append(bodies, i)
		fmt.Fprintf(&body, "func ex%d() {\n%s}\n\n", i, e.code)
		fmt.Fprintf(&calls, "\tfmt.Println(\"--- %d\")\n\tex%d()\n", i, i)
	}
	body.WriteString("func main() {\n" + calls.String() + "}\n")
	parts := regexp.MustCompile(`--- (\d+)\n`).Split(readmeRun(t, body.String()), -1)
	if len(parts) != len(bodies)+1 {
		t.Fatalf("got %d outputs for %d examples", len(parts)-1, len(bodies))
	}
	for k, i := range bodies {
		if parts[k+1] != examples[i].printed {
			t.Errorf("example %d printed %q; the page shows %q", i, parts[k+1], examples[i].printed)
		}
	}
}

// Given the Perl page, when its function examples are compared with the Go page, then the printed values are equal.
// Both bindings call the same numerical core with the same inputs and the same print format.
func TestReadmePerlPageShowsTheValuesOfTheGoPage(t *testing.T) {
	section := regexp.MustCompile("(?s)### `(\\w+)`\n.*?Prints:\n\n```text\n(.*?)```")
	perl := map[string]string{}
	for _, m := range section.FindAllStringSubmatch(docsRead(t, "../docs/perl.md"), -1) {
		perl[m[1]] = m[2]
	}
	checked := 0
	for _, m := range section.FindAllStringSubmatch(docsRead(t, "README.md"), -1) {
		snake := regexp.MustCompile(`([a-z0-9])([A-Z])`).ReplaceAllString(m[1], "${1}_${2}")
		want, ok := perl[strings.ToLower(snake)]
		if !ok {
			continue
		}
		checked++
		if want != m[2] {
			t.Errorf("%s: the Perl page shows %q; the Go page shows %q", m[1], want, m[2])
		}
	}
	if checked < 20 {
		t.Fatalf("compared only %d functions", checked)
	}
}
