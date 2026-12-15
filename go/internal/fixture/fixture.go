// Package fixture reads the shared tab-separated reference tables.
package fixture

import (
	"bufio"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

// Table holds column names and unconverted row fields.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects rows with a different field count.
func Read(path string) (*Table, error) {
	return ReadFS(os.DirFS(filepath.Dir(path)), filepath.Base(path))
}

// ReadFS reads a table from a caller-selected file system.
func ReadFS(root fs.FS, name string) (*Table, error) {
	data, err := fs.ReadFile(root, name)
	if err != nil {
		return nil, err
	}
	table := &Table{}
	scanner := bufio.NewScanner(strings.NewReader(string(data)))
	scanner.Buffer(make([]byte, 4096), len(data)+1)
	for scanner.Scan() {
		line := scanner.Text()
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture row has %d fields; want %d", len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, err
	}
	return table, nil
}

// Col returns the named column index, or -1 when absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a number; a dash indicates an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; a dash indicates no values.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, text := range fields {
		v, err := strconv.ParseFloat(text, 64)
		if err != nil {
			return nil, err
		}
		values[i] = v
	}
	return values, nil
}
