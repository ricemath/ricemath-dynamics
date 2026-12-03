package dynamicscgo

import "unsafe"

// pointer supplies a non-null, pointer-free element even for empty slices, as C requires.
// C uses each pointer only during the call; it never retains Go memory.
func pointer[T any, U any](s []T) *U {
	if len(s) == 0 {
		s = make([]T, 1)
	}
	return (*U)(unsafe.Pointer(unsafe.SliceData(s)))
}
