//go:build cgo

package hepspectralcgo

/*
#include "ricemath_hep_spectral.h"
*/
import "C"

import (
	"math"
	"runtime/cgo"
	"unsafe"
)

// callback holds the Go function of one C call. The user data pointer of the
// C call points to a runtime/cgo.Handle of the callback.
type callback struct {
	phi      func(float64) (float64, float64)
	f        func(float64) float64
	status   C.int32_t
	panicked bool
	value    any
}

// run calls fn with the user data pointer. When a Go function panicked in a
// trampoline, run panics again with the saved value after fn returns.
func (c *callback) run(fn func(ctx unsafe.Pointer)) {
	h := cgo.NewHandle(c)
	defer h.Delete()
	// The pointer is to a Go variable that holds no Go pointer: a handle is an integer.
	fn(unsafe.Pointer(&h)) //nolint:gosec // C boundary: user data pointer to a cgo.Handle
	if c.panicked {
		panic(c.value)
	}
}

// fromContext finds the callback of a user data pointer.
func fromContext(ctx unsafe.Pointer) *callback {
	h := *(*cgo.Handle)(ctx) //nolint:gosec // C boundary: the user data pointer is the address of a cgo.Handle
	cb, ok := h.Value().(*callback)
	if !ok {
		return &callback{panicked: true}
	}
	return cb
}

// stop saves the first panic. The caller then returns NaN to the Rust code.
func (c *callback) stop() {
	if v := recover(); v != nil && !c.panicked {
		c.panicked, c.value = true, v
	}
}

// callPhi calls the characteristic function. After a panic it gives NaN.
func (c *callback) callPhi(x float64) (re, im float64) {
	re, im = math.NaN(), math.NaN()
	if c.panicked {
		return re, im
	}
	defer c.stop()
	return c.phi(x)
}

// callF calls the integrand. After a panic it gives NaN.
func (c *callback) callF(x float64) (v float64) {
	v = math.NaN()
	if c.panicked {
		return v
	}
	defer c.stop()
	return c.f(x)
}

//export goPhi64
func goPhi64(x C.double, ctx unsafe.Pointer) C.Pair64 {
	re, im := fromContext(ctx).callPhi(float64(x))
	return C.Pair64{first: C.double(re), second: C.double(im)}
}

//export goIntegrand64
func goIntegrand64(x C.double, ctx unsafe.Pointer) C.double {
	return C.double(fromContext(ctx).callF(float64(x)))
}

//export goPhi32
func goPhi32(x C.float, ctx unsafe.Pointer) C.Pair32 {
	re, im := fromContext(ctx).callPhi(float64(x))
	return C.Pair32{first: C.float(re), second: C.float(im)}
}

//export goIntegrand32
func goIntegrand32(x C.float, ctx unsafe.Pointer) C.float {
	return C.float(fromContext(ctx).callF(float64(x)))
}
