package dynamics

import (
	"errors"
	"math"
	"reflect"
	"strconv"
)

// Sentinels identify error variants through errors.Is.
var (
	ErrInvalidInput        = errors.New("invalid input")
	ErrUnstable            = errors.New("unstable")
	ErrNotPositiveDefinite = errors.New("mass matrix not positive definite")
	ErrNotConverged        = errors.New("no convergence")
)

// InvalidInputError identifies an invalid argument and its cause.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is this variant sentinel.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// UnstableError gives the exclusive upper bound on the time step.
type UnstableError[T Float] struct{ Limit T }

func (e *UnstableError[T]) Error() string {
	v := float64(e.Limit)
	text := strconv.FormatFloat(v, 'f', -1, reflect.TypeOf(e.Limit).Bits())
	if math.IsInf(v, 1) {
		text = "inf"
	}
	if math.IsInf(v, -1) {
		text = "-inf"
	}
	return "unstable: dt must be less than " + text
}

// Is reports whether target is this variant sentinel.
func (e *UnstableError[T]) Is(target error) bool { return target == ErrUnstable }

// NotPositiveDefiniteError identifies the first nonpositive mass matrix pivot.
type NotPositiveDefiniteError struct{ Column int }

func (e *NotPositiveDefiniteError) Error() string {
	return "mass matrix not positive definite at column " + strconv.Itoa(e.Column)
}

// Is reports whether target is this variant sentinel.
func (e *NotPositiveDefiniteError) Is(target error) bool { return target == ErrNotPositiveDefinite }

// NotConvergedError gives the number of completed iteration sweeps.
type NotConvergedError struct{ Sweeps uint32 }

func (e *NotConvergedError) Error() string {
	return "no convergence after " + strconv.FormatUint(uint64(e.Sweeps), 10) + " sweeps"
}

// Is reports whether target is this variant sentinel.
func (e *NotConvergedError) Is(target error) bool { return target == ErrNotConverged }
