package dynamics

import (
	"fmt"
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

const docsOutputMarker = "<!-- expected output of go/example_test.go -->"

func docsRead(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func docsParse(t *testing.T, name, source string) (*token.FileSet, *ast.File) {
	t.Helper()
	set := token.NewFileSet()
	file, err := parser.ParseFile(set, name, source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	return set, file
}

func docsOutputCheck(document, expected string) error {
	before, after, ok := strings.Cut(document, docsOutputMarker+"\n\n```text\n")
	if !ok {
		return fmt.Errorf("docs/go.md: missing expected output block")
	}
	actual, _, ok := strings.Cut(after, "```")
	if !ok {
		return fmt.Errorf("docs/go.md: unterminated expected output block")
	}
	want, got := strings.Split(expected, "\n"), strings.Split(actual, "\n")
	firstLine := strings.Count(before, "\n") + 4
	for i := 0; i < max(len(want), len(got)); i++ {
		w, g := "<missing>", "<missing>"
		if i < len(want) {
			w = want[i]
		}
		if i < len(got) {
			g = got[i]
		}
		if w != g {
			return fmt.Errorf("docs/go.md:%d: output line %d: got %q; want %q", firstLine+i, i+1, g, w)
		}
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	document := string(repoFile(t, "docs/go.md"))
	source := docsRead(t, "example_test.go")
	set, file := docsParse(t, "example_test.go", source)
	outputs := map[string]string{}
	for _, example := range doc.Examples(file) {
		outputs["Example"+example.Name] = example.Output
	}
	var expected strings.Builder
	marked := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok {
			continue
		}
		body := source[set.Position(fn.Pos()).Offset:set.Position(fn.End()).Offset]
		_, tail, start := strings.Cut(body, "// docs:start\n")
		code, _, end := strings.Cut(tail, "\t// docs:end")
		if !start || !end {
			continue
		}
		marked++
		code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
		if !strings.Contains(document, "```go\n"+code+"```") {
			t.Errorf("docs/go.md: missing Go block for %s", fn.Name.Name)
		}
		expected.WriteString(outputs[fn.Name.Name])
	}
	if marked != 2 {
		t.Fatalf("want two marked examples, got %d", marked)
	}
	if err := docsOutputCheck(document, expected.String()); err != nil {
		t.Error(err)
	}
	// A changed documented output must produce a diagnostic with the document line.
	changed := strings.Replace(document, docsOutputMarker+"\n\n```text\n", docsOutputMarker+"\n\n```text\nchanged output\n", 1)
	if err := docsOutputCheck(changed, expected.String()); err == nil || !strings.Contains(err.Error(), "docs/go.md:") || !strings.Contains(err.Error(), "output line 1") {
		t.Fatalf("changed output was not diagnosed with its line: %v", err)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	document := string(repoFile(t, "docs/go.md"))
	_, file := docsParse(t, "spectrum_test.go", docsRead(t, "spectrum_test.go"))
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn, func(node ast.Node) bool {
			entry, isEntry := node.(*ast.KeyValueExpr)
			if !isEntry {
				return true
			}
			key, ok := entry.Key.(*ast.BasicLit)
			if !ok || key.Kind != token.STRING {
				return true
			}
			value := entry.Value
			if generic, isIndex := value.(*ast.IndexExpr); isIndex {
				value = generic.X
			}
			name, ok := value.(*ast.Ident)
			if !ok {
				return true
			}
			rust, err := strconv.Unquote(key.Value)
			if err != nil {
				t.Fatal(err)
			}
			count++
			if !strings.Contains(document, "| `"+rust+"` | `"+name.Name+"` |") {
				t.Errorf("docs/go.md: missing API mapping %s -> %s", rust, name.Name)
			}
			return false
		})
	}
	if count != 38 {
		t.Fatalf("want 38 function mappings, got %d", count)
	}
}

// docsPageFiles are the pages that only read files of the module folder.
var docsPageFiles = []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"}

// Given the head, when README.md is read, then its headings are in order.
func TestDocsPageHasSectionsInOrder(t *testing.T) {
	page := docsRead(t, "README.md")
	last := -1
	for _, heading := range []string{"\n## Install\n", "\n## Quick start\n", "\n## Functions\n", "\n## Errors\n", "\n## Accuracy\n", "\n## Release notes\n"} {
		at := strings.Index(page, heading)
		if at < 0 || at < last {
			t.Fatalf("README.md: heading %q is missing or out of order", strings.TrimSpace(heading))
		}
		last = at
	}
	if !strings.Contains(page, "go get ricemath.com/dynamics@latest") {
		t.Error("README.md: missing the go get line")
	}
}

// docsFirstMarked returns the first marked example code and its output.
func docsFirstMarked(t *testing.T) (markedCode, markedOutput string) {
	t.Helper()
	source := docsRead(t, "example_test.go")
	set, file := docsParse(t, "example_test.go", source)
	outputs := map[string]string{}
	for _, example := range doc.Examples(file) {
		outputs["Example"+example.Name] = example.Output
	}
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok {
			continue
		}
		body := source[set.Position(fn.Pos()).Offset:set.Position(fn.End()).Offset]
		_, tail, start := strings.Cut(body, "// docs:start\n")
		code, _, end := strings.Cut(tail, "\t// docs:end")
		if start && end {
			return strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t"), outputs[fn.Name.Name]
		}
	}
	t.Fatal("no marked example")
	return "", ""
}

// docsExampleCheck compares the page blocks with the first marked example.
func docsExampleCheck(page, code, output string) error {
	indented := "\t" + strings.ReplaceAll(strings.TrimSuffix(code, "\n"), "\n", "\n\t") + "\n"
	if !strings.Contains(page, code) && !strings.Contains(page, indented) {
		return fmt.Errorf("README.md: the first marked example is not in the page")
	}
	want := strings.Split(strings.TrimSuffix(output, "\n"), "\n")
	_, after, ok := strings.Cut(page, "Prints:\n```text\n"+want[0])
	if !ok {
		return fmt.Errorf("README.md: output line 1: want %q", want[0])
	}
	got := strings.Split(strings.TrimSuffix(strings.SplitN(want[0]+after, "```", 2)[0], "\n"), "\n")
	for i := 0; i < max(len(want), len(got)); i++ {
		w, g := "<missing>", "<missing>"
		if i < len(want) {
			w = want[i]
		}
		if i < len(got) {
			g = got[i]
		}
		if w != g {
			return fmt.Errorf("README.md: output line %d: got %q; want %q", i+1, g, w)
		}
	}
	return nil
}

// Given the head, when README.md is read, then it holds the first marked example and its output.
func TestDocsPageHoldsFirstMarkedExample(t *testing.T) {
	code, output := docsFirstMarked(t)
	page := docsRead(t, "README.md")
	if err := docsExampleCheck(page, code, output); err != nil {
		t.Fatal(err)
	}
	changed := strings.Replace(page, "a=-39.4784176", "a=-39.4784177", 1)
	if err := docsExampleCheck(changed, code, output); err == nil || !strings.Contains(err.Error(), "output line 1") {
		t.Fatalf("changed output was not diagnosed with its line: %v", err)
	}
}

var docsLink = regexp.MustCompile("(?s)```.*?```|`[^`]*`|\\[[^\\]]*\\]\\(([^)\\s]+)\\)")

// Given the pages, when their links are read, then each is a file of this folder or starts with https://.
func TestDocsPageLinks(t *testing.T) {
	for _, name := range docsPageFiles {
		for _, m := range docsLink.FindAllStringSubmatch(docsRead(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			file, _, _ := strings.Cut(target, "#")
			if file == "" {
				continue
			}
			if _, err := os.Stat(file); err != nil {
				t.Errorf("%s: link %q is not https:// and not a file here", name, target)
			}
		}
	}
}

// Given the head, when CHANGELOG.md is read, then its top version equals Version and it names the tag form.
func TestDocsChangelogTopVersion(t *testing.T) {
	text := docsRead(t, "CHANGELOG.md")
	_, after, ok := strings.Cut(text, "\n## [")
	if !ok {
		t.Fatal("CHANGELOG.md: no version heading")
	}
	top, _, _ := strings.Cut(after, "]")
	if top != Version {
		t.Errorf("CHANGELOG.md: top version %q; Version is %q", top, Version)
	}
	if !strings.Contains(text, "`go/v<version>`") {
		t.Error("CHANGELOG.md: missing the tag form go/v<version>")
	}
}

// Given the files of this folder, when they are read, then none has a replace line for this module.
func TestDocsNoReplaceLine(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md", "CHANGELOG.md", "doc.go", "dynamics.go"} {
		text := docsRead(t, name)
		if strings.Contains(text, "replace ricemath.com/dynamics") || strings.Contains(text, "github.com/ricemath/ricemath-dynamics-rust/go") {
			t.Errorf("%s: has a replace line or the old path", name)
		}
	}
}
