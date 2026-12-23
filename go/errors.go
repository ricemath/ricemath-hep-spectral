package hepspectral

import (
	"errors"
	"fmt"
)

// Sentinels for errors.Is. Each matches the error type of the same name.
var (
	// ErrInvalidInput matches *InvalidInputError (Rust Error::InvalidInput).
	ErrInvalidInput = errors.New("invalid input")
	// ErrLength matches *LengthError (Rust Error::Length).
	ErrLength = errors.New("wrong length")
	// ErrOverflow matches *OverflowError (Rust Error::Overflow).
	ErrOverflow = errors.New("overflow")
	// ErrWrite matches *WriteError (Rust Error::Write).
	ErrWrite = errors.New("write error")
)

// InvalidInputError is Rust Error::InvalidInput: an argument breaks a rule.
type InvalidInputError struct {
	Name   string
	Reason string
}

// Error gives the text of the Rust Display.
func (e *InvalidInputError) Error() string { return e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// LengthError is Rust Error::Length: a slice has the wrong length.
type LengthError struct {
	Name     string
	Expected int
	Found    int
}

// Error gives the text of the Rust Display.
func (e *LengthError) Error() string {
	return fmt.Sprintf("%s: length %d, expected %d", e.Name, e.Found, e.Expected)
}

// Is reports whether target is ErrLength.
func (e *LengthError) Is(target error) bool { return target == ErrLength }

// OverflowError is Rust Error::Overflow: the value does not fit its type.
type OverflowError struct {
	Function string
}

// Error gives the text of the Rust Display.
func (e *OverflowError) Error() string { return e.Function + ": the value does not fit" }

// Is reports whether target is ErrOverflow.
func (e *OverflowError) Is(target error) bool { return target == ErrOverflow }

// WriteError is Rust Error::Write: the writer reported an error.
type WriteError struct{}

// Error gives the text of the Rust Display.
func (e *WriteError) Error() string { return "the writer reported an error" }

// Is reports whether target is ErrWrite.
func (e *WriteError) Is(target error) bool { return target == ErrWrite }
