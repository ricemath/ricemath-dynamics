package dynamics

import (
	"fmt"
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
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
