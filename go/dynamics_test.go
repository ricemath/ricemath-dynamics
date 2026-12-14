package dynamics

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"ricemath.com/dynamics/internal/fixture"
)

func TestModule(t *testing.T) {
	data, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module ricemath.com/dynamics\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatal("go.sum must not exist", err)
	}
}

// Given a clone, when its versions are read, then the Go and Rust versions agree.
func TestRepositoryVersion(t *testing.T) {
    data := repoFile(t, "Cargo.toml")
    if !strings.Contains(string(data), "version = \""+Version+"\"") {
        t.Fatal("version differs from Cargo.toml")
    }
}

func checkError[E error](t *testing.T, value E, sentinel error, text string) {
	t.Helper()
	wrapped := fmt.Errorf("wrapped: %w", value)
	for _, target := range []error{ErrInvalidInput, ErrUnstable, ErrNotPositiveDefinite, ErrNotConverged} {
		if errors.Is(wrapped, target) != errors.Is(sentinel, target) {
			t.Fatalf("wrong sentinel match: %v", target)
		}
	}
	var found E
	if !errors.As(wrapped, &found) || !reflect.DeepEqual(found, value) {
		t.Fatal("errors.As lost fields")
	}
	if value.Error() != text {
		t.Fatalf("got %q, want %q", value.Error(), text)
	}
}

func TestErrors(t *testing.T) {
	checkError(t, &InvalidInputError{Name: "dt", Reason: "x"}, ErrInvalidInput, "invalid input dt: x")
	checkError(t, &UnstableError[float64]{Limit: 0.5}, ErrUnstable, "unstable: dt must be less than 0.5")
	checkError(t, &NotPositiveDefiniteError{Column: 1}, ErrNotPositiveDefinite, "mass matrix not positive definite at column 1")
	checkError(t, &NotConvergedError{Sweeps: 30}, ErrNotConverged, "no convergence after 30 sweeps")
	type scalar float32
	checkError(t, &UnstableError[scalar]{Limit: 0.1}, ErrUnstable, "unstable: dt must be less than 0.1")
	for _, c := range []struct {
		value float64
		text  string
	}{{math.Inf(1), "inf"}, {math.Inf(-1), "-inf"}, {math.NaN(), "NaN"}, {math.Copysign(0, -1), "-0"}, {1e-20, "0.00000000000000000001"}} {
		got := (&UnstableError[float64]{Limit: c.value}).Error()
		if got != "unstable: dt must be less than "+c.text {
			t.Fatal(got)
		}
	}
}

func TestFixtureTables(t *testing.T) {
	for _, c := range []struct {
		file, header string
		rows         int
	}{
		{"cases.tsv", "function method case args record index error o scale k x", 1935},
		{"cases_f32.tsv", "function method case args record index error o scale k x", 1935},
		{"records.tsv", "record values", 4},
	} {
		table, err := fixture.Read("testdata/fixtures/" + c.file)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != c.rows || !reflect.DeepEqual(table.Columns, strings.Fields(c.header)) {
			t.Fatalf("wrong table: %s", c.file)
		}
		for i, name := range table.Columns {
			if table.Col(name) != i {
				t.Fatal(name)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("missing column found")
		}
	}
}

func TestFixtureFailures(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad.tsv")
	for _, data := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n"} {
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("accepted wrong field count")
		}
	}
	if _, err := fixture.Read(path + ".absent"); err == nil {
		t.Fatal("accepted absent file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25"} {
		v, ok, err := fixture.Float(field)
		if err != nil || ok != (field != "-") {
			t.Fatal(field, err)
		}
		if (field == "nan" && !math.IsNaN(v)) || (field == "inf" && !math.IsInf(v, 1)) || (field == "-inf" && !math.IsInf(v, -1)) || (field == "1.25" && v != 1.25) {
			t.Fatal(field, v)
		}
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("accepted invalid number")
	}
	values, err := fixture.Floats("1;2", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1, 2}) {
		t.Fatal(values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal(values, err)
	}
	if _, err := fixture.Floats("1,bad", ","); err == nil {
		t.Fatal("accepted invalid list")
	}
}
