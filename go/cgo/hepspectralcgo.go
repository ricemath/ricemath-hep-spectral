//go:build cgo

package hepspectralcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_hep_spectral_capi.a -ldl -lpthread -lm
#include "ricemath_hep_spectral.h"

extern Pair64 goPhi64(double, void *);
extern double goIntegrand64(double, void *);
extern Pair32 goPhi32(float, void *);
extern float goIntegrand32(float, void *);
*/
import "C"

import (
	"fmt"
	"unsafe"

	hepspectral "ricemath.com/hep-spectral"
)

// failure maps a status and the error record of the C library to the error
// types of package hepspectral. A status 4 (null pointer or callback) is an
// invalid input. A status 5 is an internal error of the Rust code.
func failure(status C.int32_t, d *C.Detail) error {
	if status == C.RM_HEPSPECTRAL_OK {
		return nil
	}
	name := detailText(d.name[:], d.name_len)
	reason := detailText(d.reason[:], d.reason_len)
	switch status {
	case C.RM_HEPSPECTRAL_INVALID, C.RM_HEPSPECTRAL_NULL:
		return &hepspectral.InvalidInputError{Name: name, Reason: reason}
	case C.RM_HEPSPECTRAL_LENGTH:
		return &hepspectral.LengthError{Name: name}
	case C.RM_HEPSPECTRAL_OVERFLOW:
		return &hepspectral.OverflowError{Function: name}
	}
	return fmt.Errorf("hepspectralcgo: internal error (status %d): %s: %s", int32(status), name, reason)
}

// detailText copies the first n bytes of a text field of the error record.
func detailText(field []C.uint8_t, n C.size_t) string {
	out := make([]byte, min(int(n), len(field)))
	for i := range out {
		out[i] = byte(field[i])
	}
	return string(out)
}

// dims converts a pair of sizes. A negative size becomes a huge one, which the
// C library rejects.
func dims(s [2]int) [2]C.size_t { return [2]C.size_t{C.size_t(s[0]), C.size_t(s[1])} }

// nullArgument is the error for a nil callback or a nil limits pointer.
func nullArgument(name, reason string) error {
	return &hepspectral.InvalidInputError{Name: name, Reason: reason}
}

// ptr64 gives the address of the first element of s, or nil for an empty slice.
func ptr64(s []float64) *C.double {
	return (*C.double)(unsafe.Pointer(unsafe.SliceData(s)))
}

// in64 is the read-only slice shape of the C library.
func in64(s []float64) C.Input64 { return C.Input64{data: ptr64(s), len: C.size_t(len(s))} }

// out64 is the writable slice shape. The staging buffer has the same size.
func out64(s []float64) C.Output64 {
	return C.Output64{data: ptr64(s), staging: ptr64(make([]float64, len(s))), len: C.size_t(len(s))}
}

// tri64 is the shape of a list of three-component vectors.
func tri64(s [][3]float64) C.Triples64 {
	return C.Triples64{
		data: (*[3]C.double)(unsafe.Pointer(unsafe.SliceData(s))),
		len:  C.size_t(len(s)),
	}
}

func par64(p hepspectral.Langaus[float64]) C.Langaus64 {
	return C.Langaus64{location: C.double(p.Location), width: C.double(p.Width), sigma: C.double(p.Sigma)}
}

func lim64(l *hepspectral.InversionLimits[float64]) C.Limits64 {
	return C.Limits64{tolerance: C.double(l.Tolerance), t_max: C.double(l.TMax), max_panels: C.size_t(l.MaxPanels)}
}

func inv64(r C.Inverted64) hepspectral.Inverted[float64] {
	return hepspectral.Inverted[float64]{Value: float64(r.value), Error: float64(r.error)}
}

// LangausPdf is the Rust function langaus_pdf.
func LangausPdf(x float64, p hepspectral.Langaus[float64]) (float64, error) {
	var r C.double
	var d C.Detail
	st := C.rm_hepspectral_langaus_pdf(C.LangausPdf64{x: C.double(x), parameters: par64(p), result: &r}, &d)
	return float64(r), failure(st, &d)
}

// LangausCdf is the Rust function langaus_cdf.
func LangausCdf(x float64, p hepspectral.Langaus[float64]) (float64, error) {
	var r C.double
	var d C.Detail
	st := C.rm_hepspectral_langaus_cdf(C.LangausCdf64{x: C.double(x), parameters: par64(p), result: &r}, &d)
	return float64(r), failure(st, &d)
}

// LangausPdfU is the Rust function langaus_pdf_u.
func LangausPdfU(x float64, p, stdDev hepspectral.Langaus[float64]) (value, uncertainty float64, err error) {
	var r C.Pair64
	var d C.Detail
	args := C.LangausPdfU64{x: C.double(x), parameters: par64(p), std_dev: par64(stdDev), result: &r}
	err = failure(C.rm_hepspectral_langaus_pdf_u(args, &d), &d)
	return float64(r.first), float64(r.second), err
}

// LangausCdfU is the Rust function langaus_cdf_u.
func LangausCdfU(x float64, p, stdDev hepspectral.Langaus[float64]) (value, uncertainty float64, err error) {
	var r C.Pair64
	var d C.Detail
	args := C.LangausCdfU64{x: C.double(x), parameters: par64(p), std_dev: par64(stdDev), result: &r}
	err = failure(C.rm_hepspectral_langaus_cdf_u(args, &d), &d)
	return float64(r.first), float64(r.second), err
}

// LangausMode is the Rust function langaus_mode.
func LangausMode(p hepspectral.Langaus[float64]) (float64, error) {
	var r C.double
	var d C.Detail
	st := C.rm_hepspectral_langaus_mode(C.LangausMode64{parameters: par64(p), result: &r}, &d)
	return float64(r), failure(st, &d)
}

// FoxWolfram is the Rust function fox_wolfram.
func FoxWolfram(momenta [][3]float64, out []float64) error {
	var d C.Detail
	return failure(C.rm_hepspectral_fox_wolfram(C.FoxWolfram64{momenta: tri64(momenta), out: out64(out)}, &d), &d)
}

// FoxWolframU is the Rust function fox_wolfram_u.
func FoxWolframU(momenta, stdDev [][3]float64, out, outStdDev []float64) error {
	var d C.Detail
	args := C.FoxWolframU64{momenta: tri64(momenta), std_dev: tri64(stdDev), out: out64(out), out_std_dev: out64(outStdDev)}
	return failure(C.rm_hepspectral_fox_wolfram_u(args, &d), &d)
}

// ComputeThrust is the Rust function thrust.
func ComputeThrust(momenta [][3]float64) (hepspectral.Thrust[float64], error) {
	var d C.Detail
	var o [12]float64
	args := C.ThrustArgs64{momenta: tri64(momenta), out: ptr64(o[:])}
	err := failure(C.rm_hepspectral_thrust(args, &d), &d)
	return thrustOf(o), err
}

func thrustOf[T hepspectral.Float](o [12]T) hepspectral.Thrust[T] {
	return hepspectral.Thrust[T]{
		Thrust: o[0], Axis: [3]T{o[1], o[2], o[3]},
		Major: o[4], MajorAxis: [3]T{o[5], o[6], o[7]},
		Minor: o[8], MinorAxis: [3]T{o[9], o[10], o[11]},
	}
}

// ComputeThrustU is the Rust function thrust_u.
func ComputeThrustU(momenta, stdDev [][3]float64) (hepspectral.Thrust[float64], float64, error) {
	var d C.Detail
	var o [12]float64
	var u float64
	args := C.ThrustUArgs64{momenta: tri64(momenta), std_dev: tri64(stdDev), out: ptr64(o[:]), out_std_dev: (*C.double)(unsafe.Pointer(&u))}
	err := failure(C.rm_hepspectral_thrust_u(args, &d), &d)
	return thrustOf(o), u, err
}

// ComputeSphericity is the Rust function sphericity.
func ComputeSphericity(momenta [][3]float64) (hepspectral.Sphericity[float64], error) {
	var d C.Detail
	var o [5]float64
	args := C.SphericityArgs64{momenta: tri64(momenta), out: ptr64(o[:])}
	err := failure(C.rm_hepspectral_sphericity(args, &d), &d)
	return sphericityOf(o), err
}

func sphericityOf[T hepspectral.Float](o [5]T) hepspectral.Sphericity[T] {
	return hepspectral.Sphericity[T]{Sphericity: o[0], Aplanarity: o[1], Eigenvalues: [3]T{o[2], o[3], o[4]}}
}

// ComputeSphericityU is the Rust function sphericity_u.
func ComputeSphericityU(momenta, stdDev [][3]float64) (hepspectral.Sphericity[float64], [2]float64, error) {
	var d C.Detail
	var o [5]float64
	var u [2]float64
	args := C.SphericityUArgs64{momenta: tri64(momenta), std_dev: tri64(stdDev), out: ptr64(o[:]), out_std_dev: ptr64(u[:])}
	err := failure(C.rm_hepspectral_sphericity_u(args, &d), &d)
	return sphericityOf(o), u, err
}

// ComputeLinearTensor is the Rust function linear_tensor.
func ComputeLinearTensor(momenta [][3]float64) (hepspectral.LinearTensor[float64], error) {
	var d C.Detail
	var o [5]float64
	args := C.LinearTensorArgs64{momenta: tri64(momenta), out: ptr64(o[:])}
	err := failure(C.rm_hepspectral_linear_tensor(args, &d), &d)
	return linearOf(o), err
}

func linearOf[T hepspectral.Float](o [5]T) hepspectral.LinearTensor[T] {
	return hepspectral.LinearTensor[T]{C: o[0], D: o[1], Eigenvalues: [3]T{o[2], o[3], o[4]}}
}

// ComputeLinearTensorU is the Rust function linear_tensor_u.
func ComputeLinearTensorU(momenta, stdDev [][3]float64) (hepspectral.LinearTensor[float64], [2]float64, error) {
	var d C.Detail
	var o [5]float64
	var u [2]float64
	args := C.LinearTensorUArgs64{momenta: tri64(momenta), std_dev: tri64(stdDev), out: ptr64(o[:]), out_std_dev: ptr64(u[:])}
	err := failure(C.rm_hepspectral_linear_tensor_u(args, &d), &d)
	return linearOf(o), u, err
}

// EventIsotropyWorkLen is the Rust function event_isotropy_work_len.
// The result saturates at the largest Go int.
func EventIsotropyWorkLen(particles int) (int, error) {
	var r C.size_t
	var d C.Detail
	args := C.IsoLen64{particles: C.size_t(particles), result: &r}
	err := failure(C.rm_hepspectral_event_isotropy_work_len(args, &d), &d)
	maxInt := int(^uint(0) >> 1)
	if r > C.size_t(maxInt) {
		return maxInt, err
	}
	return int(r), err
}

// EventIsotropy is the Rust function event_isotropy. The metric is the arc
// length, the only one that exists.
func EventIsotropy(momenta [][3]float64, ringPoints int, metric hepspectral.RingMetric, work []float64) (float64, error) {
	_ = metric
	var d C.Detail
	var o float64
	args := C.Iso64{momenta: tri64(momenta), ring_points: C.size_t(ringPoints), work: ptr64(work), work_len: C.size_t(len(work)), out: (*C.double)(unsafe.Pointer(&o))}
	err := failure(C.rm_hepspectral_event_isotropy(args, &d), &d)
	return o, err
}

// ComputeThrustF32 is the Rust function thrust_f32.
func ComputeThrustF32(momenta [][3]float32) (hepspectral.Thrust[float32], error) {
	var d C.Detail
	var o [12]float32
	args := C.ThrustArgs32{momenta: tri32(momenta), out: ptr32(o[:])}
	err := failure(C.rm_hepspectral_thrust_f32(args, &d), &d)
	return thrustOf(o), err
}

// ComputeThrustUF32 is the Rust function thrust_u_f32.
func ComputeThrustUF32(momenta, stdDev [][3]float32) (hepspectral.Thrust[float32], float32, error) {
	var d C.Detail
	var o [12]float32
	var u float32
	args := C.ThrustUArgs32{momenta: tri32(momenta), std_dev: tri32(stdDev), out: ptr32(o[:]), out_std_dev: (*C.float)(unsafe.Pointer(&u))}
	err := failure(C.rm_hepspectral_thrust_u_f32(args, &d), &d)
	return thrustOf(o), u, err
}

// ComputeSphericityF32 is the Rust function sphericity_f32.
func ComputeSphericityF32(momenta [][3]float32) (hepspectral.Sphericity[float32], error) {
	var d C.Detail
	var o [5]float32
	args := C.SphericityArgs32{momenta: tri32(momenta), out: ptr32(o[:])}
	err := failure(C.rm_hepspectral_sphericity_f32(args, &d), &d)
	return sphericityOf(o), err
}

// ComputeSphericityUF32 is the Rust function sphericity_u_f32.
func ComputeSphericityUF32(momenta, stdDev [][3]float32) (hepspectral.Sphericity[float32], [2]float32, error) {
	var d C.Detail
	var o [5]float32
	var u [2]float32
	args := C.SphericityUArgs32{momenta: tri32(momenta), std_dev: tri32(stdDev), out: ptr32(o[:]), out_std_dev: ptr32(u[:])}
	err := failure(C.rm_hepspectral_sphericity_u_f32(args, &d), &d)
	return sphericityOf(o), u, err
}

// ComputeLinearTensorF32 is the Rust function linear_tensor_f32.
func ComputeLinearTensorF32(momenta [][3]float32) (hepspectral.LinearTensor[float32], error) {
	var d C.Detail
	var o [5]float32
	args := C.LinearTensorArgs32{momenta: tri32(momenta), out: ptr32(o[:])}
	err := failure(C.rm_hepspectral_linear_tensor_f32(args, &d), &d)
	return linearOf(o), err
}

// ComputeLinearTensorUF32 is the Rust function linear_tensor_u_f32.
func ComputeLinearTensorUF32(momenta, stdDev [][3]float32) (hepspectral.LinearTensor[float32], [2]float32, error) {
	var d C.Detail
	var o [5]float32
	var u [2]float32
	args := C.LinearTensorUArgs32{momenta: tri32(momenta), std_dev: tri32(stdDev), out: ptr32(o[:]), out_std_dev: ptr32(u[:])}
	err := failure(C.rm_hepspectral_linear_tensor_u_f32(args, &d), &d)
	return linearOf(o), u, err
}

// EventIsotropyWorkLenF32 is the Rust function event_isotropy_work_len_f32.
// The result saturates at the largest Go int.
func EventIsotropyWorkLenF32(particles int) (int, error) {
	var r C.size_t
	var d C.Detail
	args := C.IsoLen32{particles: C.size_t(particles), result: &r}
	err := failure(C.rm_hepspectral_event_isotropy_work_len_f32(args, &d), &d)
	maxInt := int(^uint(0) >> 1)
	if r > C.size_t(maxInt) {
		return maxInt, err
	}
	return int(r), err
}

// EventIsotropyF32 is the Rust function event_isotropy_f32.
func EventIsotropyF32(momenta [][3]float32, ringPoints int, metric hepspectral.RingMetric, work []float32) (float32, error) {
	_ = metric
	var d C.Detail
	var o float32
	args := C.Iso32{momenta: tri32(momenta), ring_points: C.size_t(ringPoints), work: ptr32(work), work_len: C.size_t(len(work)), out: (*C.float)(unsafe.Pointer(&o))}
	err := failure(C.rm_hepspectral_event_isotropy_f32(args, &d), &d)
	return o, err
}

// JetImageFilter is the Rust function jet_image_filter.
func JetImageFilter(image []float64, shape [2]int, kernel []float64, kernelShape [2]int, out, scratch []float64) error {
	var d C.Detail
	args := C.JetImageFilter64{
		image: in64(image), shape: dims(shape), kernel: in64(kernel), kernel_shape: dims(kernelShape),
		out: out64(out), scratch: out64(scratch),
	}
	return failure(C.rm_hepspectral_jet_image_filter(args, &d), &d)
}

// JetImageFilterU is the Rust function jet_image_filter_u.
func JetImageFilterU(image, stdDev []float64, shape [2]int, kernel []float64, kernelShape [2]int, out, outStdDev, scratch []float64) error {
	var d C.Detail
	args := C.JetImageFilterU64{
		image: in64(image), std_dev: in64(stdDev), shape: dims(shape), kernel: in64(kernel), kernel_shape: dims(kernelShape),
		out: out64(out), out_std_dev: out64(outStdDev), scratch: out64(scratch),
	}
	return failure(C.rm_hepspectral_jet_image_filter_u(args, &d), &d)
}

// DensityAt is the Rust function density_at. A panic of phi stops the
// integration and the panic then goes on in the caller.
func DensityAt(phi func(float64) (float64, float64), x float64, limits *hepspectral.InversionLimits[float64]) (hepspectral.Inverted[float64], error) {
	if phi == nil || limits == nil {
		return hepspectral.Inverted[float64]{}, nullArgument("phi", "a callback and limits are required")
	}
	var r C.Inverted64
	var d C.Detail
	cb := &callback{phi: func(t float64) (float64, float64) {
		re, im := phi(float64(t))
		return float64(re), float64(im)
	}}
	cb.run(func(ctx unsafe.Pointer) {
		args := C.DensityAt64{phi: C.Phi64(C.goPhi64), context: ctx, x: C.double(x), limits: lim64(limits), result: &r}
		cb.status = C.rm_hepspectral_density_at(args, &d)
	})
	return inv64(r), failure(cb.status, &d)
}

// DistributionAt is the Rust function distribution_at.
func DistributionAt(phi func(float64) (float64, float64), x float64, limits *hepspectral.InversionLimits[float64]) (hepspectral.Inverted[float64], error) {
	if phi == nil || limits == nil {
		return hepspectral.Inverted[float64]{}, nullArgument("phi", "a callback and limits are required")
	}
	var r C.Inverted64
	var d C.Detail
	cb := &callback{phi: func(t float64) (float64, float64) {
		re, im := phi(float64(t))
		return float64(re), float64(im)
	}}
	cb.run(func(ctx unsafe.Pointer) {
		args := C.DistributionAt64{phi: C.Phi64(C.goPhi64), context: ctx, x: C.double(x), limits: lim64(limits), result: &r}
		cb.status = C.rm_hepspectral_distribution_at(args, &d)
	})
	return inv64(r), failure(cb.status, &d)
}

// CompoundPoissonScratchLen is the Rust function compound_poisson_scratch_len.
func CompoundPoissonScratchLen(n, singleLen int) (int, error) {
	var r C.size_t
	var d C.Detail
	args := C.CompoundPoissonScratchLen64{n: C.size_t(n), single_len: C.size_t(singleLen), result: &r}
	return int(r), failure(C.rm_hepspectral_compound_poisson_scratch_len(args, &d), &d)
}

// CompoundPoisson is the Rust function compound_poisson.
func CompoundPoisson(mean float64, single, out, scratch []float64) error {
	var d C.Detail
	args := C.CompoundPoisson64{mean: C.double(mean), single: in64(single), out: out64(out), scratch: out64(scratch)}
	return failure(C.rm_hepspectral_compound_poisson(args, &d), &d)
}

// CompoundPoissonPanjer is the Rust function compound_poisson_panjer.
func CompoundPoissonPanjer(mean float64, single, out []float64) error {
	var d C.Detail
	args := C.CompoundPoissonPanjer64{mean: C.double(mean), single: in64(single), out: out64(out)}
	return failure(C.rm_hepspectral_compound_poisson_panjer(args, &d), &d)
}

// CompoundPoissonU is the Rust function compound_poisson_u.
func CompoundPoissonU(mean float64, single []float64, stdMean float64, stdSingle, out, outStdDev, scratch []float64) error {
	var d C.Detail
	args := C.CompoundPoissonU64{
		mean: C.double(mean), single: in64(single), std_mean: C.double(stdMean), std_single: in64(stdSingle),
		out: out64(out), out_std_dev: out64(outStdDev), scratch: out64(scratch),
	}
	return failure(C.rm_hepspectral_compound_poisson_u(args, &d), &d)
}

// OptimalFilter is the Rust function optimal_filter.
func OptimalFilter(pulse, slope, covariance, amplitudeWeights, timeWeights, work []float64) (float64, float64, error) {
	var r C.Pair64
	var d C.Detail
	args := C.OptimalFilter64{
		pulse: in64(pulse), slope: in64(slope), covariance: in64(covariance),
		amplitude_weights: out64(amplitudeWeights), time_weights: out64(timeWeights), work: out64(work), result: &r,
	}
	err := failure(C.rm_hepspectral_optimal_filter(args, &d), &d)
	return float64(r.first), float64(r.second), err
}

// ApplyFilter is the Rust function apply_filter.
func ApplyFilter(samples, amplitudeWeights, timeWeights []float64) (float64, float64, error) {
	var r C.Pair64
	var d C.Detail
	args := C.ApplyFilter64{
		samples: in64(samples), amplitude_weights: in64(amplitudeWeights), time_weights: in64(timeWeights), result: &r,
	}
	err := failure(C.rm_hepspectral_apply_filter(args, &d), &d)
	return float64(r.first), float64(r.second), err
}

// ApplyFilterU is the Rust function apply_filter_u.
func ApplyFilterU(samples, amplitudeWeights, timeWeights, stdDev []float64) (amp, tm, ampStd, tmStd float64, err error) {
	var r C.Quad64
	var d C.Detail
	args := C.ApplyFilterU64{
		samples: in64(samples), amplitude_weights: in64(amplitudeWeights), time_weights: in64(timeWeights),
		std_dev: in64(stdDev), result: &r,
	}
	err = failure(C.rm_hepspectral_apply_filter_u(args, &d), &d)
	return float64(r.value.first), float64(r.value.second), float64(r.std_dev.first), float64(r.std_dev.second), err
}

// SmearScratchLen is the Rust function smear_scratch_len.
func SmearScratchLen(n int, step, resolution float64) (int, error) {
	var r C.size_t
	var d C.Detail
	args := C.SmearScratchLen64{n: C.size_t(n), step: C.double(step), resolution: C.double(resolution), result: &r}
	return int(r), failure(C.rm_hepspectral_smear_scratch_len(args, &d), &d)
}

// SmearKernelScratchLen is the Rust function smear_kernel_scratch_len.
func SmearKernelScratchLen(n, kernelLen int) (int, error) {
	var r C.size_t
	var d C.Detail
	args := C.SmearKernelScratchLen64{n: C.size_t(n), kernel_len: C.size_t(kernelLen), result: &r}
	return int(r), failure(C.rm_hepspectral_smear_kernel_scratch_len(args, &d), &d)
}

// Smear is the Rust function smear.
func Smear(density []float64, step, resolution float64, out, scratch []float64) error {
	var d C.Detail
	args := C.Smear64{density: in64(density), step: C.double(step), resolution: C.double(resolution), out: out64(out), scratch: out64(scratch)}
	return failure(C.rm_hepspectral_smear(args, &d), &d)
}

// SmearKernel is the Rust function smear_kernel.
func SmearKernel(density, kernel, out, scratch []float64) error {
	var d C.Detail
	args := C.SmearKernel64{density: in64(density), kernel: in64(kernel), out: out64(out), scratch: out64(scratch)}
	return failure(C.rm_hepspectral_smear_kernel(args, &d), &d)
}

// SmearU is the Rust function smear_u.
func SmearU(density, stdDev []float64, step, resolution float64, out, outStdDev, scratch []float64) error {
	var d C.Detail
	args := C.SmearU64{
		density: in64(density), std_dev: in64(stdDev), step: C.double(step), resolution: C.double(resolution),
		out: out64(out), out_std_dev: out64(outStdDev), scratch: out64(scratch),
	}
	return failure(C.rm_hepspectral_smear_u(args, &d), &d)
}

// SmearKernelU is the Rust function smear_kernel_u.
func SmearKernelU(density, stdDev, kernel, out, outStdDev, scratch []float64) error {
	var d C.Detail
	args := C.SmearKernelU64{
		density: in64(density), std_dev: in64(stdDev), kernel: in64(kernel),
		out: out64(out), out_std_dev: out64(outStdDev), scratch: out64(scratch),
	}
	return failure(C.rm_hepspectral_smear_kernel_u(args, &d), &d)
}

// TransverseMomentum is the Rust function transverse_momentum. A panic of f
// stops the sum and the panic then goes on in the caller.
func TransverseMomentum(f func(float64) float64, q, step float64, terms int) (hepspectral.Inverted[float64], error) {
	if f == nil {
		return hepspectral.Inverted[float64]{}, nullArgument("f", "a callback is required")
	}
	var r C.Inverted64
	var d C.Detail
	cb := &callback{f: func(t float64) float64 { return float64(f(float64(t))) }}
	cb.run(func(ctx unsafe.Pointer) {
		args := C.TransverseMomentum64{
			f: C.Integrand64(C.goIntegrand64), context: ctx, q: C.double(q), step: C.double(step), terms: C.size_t(terms), result: &r,
		}
		cb.status = C.rm_hepspectral_transverse_momentum(args, &d)
	})
	return inv64(r), failure(cb.status, &d)
}

// BeamTune is the Rust function beam_tune.
func BeamTune(turns, work []float64) (float64, error) {
	var r C.double
	var d C.Detail
	st := C.rm_hepspectral_beam_tune(C.BeamTune64{turns: in64(turns), work: out64(work), result: &r}, &d)
	return float64(r), failure(st, &d)
}

// BeamTuneU is the Rust function beam_tune_u.
func BeamTuneU(turns, stdDev, work []float64) (float64, float64, error) {
	var r C.Pair64
	var d C.Detail
	args := C.BeamTuneU64{turns: in64(turns), std_dev: in64(stdDev), work: out64(work), result: &r}
	err := failure(C.rm_hepspectral_beam_tune_u(args, &d), &d)
	return float64(r.first), float64(r.second), err
}

// WienerDeconvolve is the Rust function wiener_deconvolve.
func WienerDeconvolve(data, response, noisePower, signalPower, out, scratch []float64) error {
	var d C.Detail
	args := C.WienerDeconvolve64{
		data: in64(data), response: in64(response), noise_power: in64(noisePower), signal_power: in64(signalPower),
		out: out64(out), scratch: out64(scratch),
	}
	return failure(C.rm_hepspectral_wiener_deconvolve(args, &d), &d)
}

// WienerDeconvolveU is the Rust function wiener_deconvolve_u.
func WienerDeconvolveU(data, response, noisePower, signalPower, stdDev, out, outStdDev, scratch []float64) error {
	var d C.Detail
	args := C.WienerDeconvolveU64{
		data: in64(data), response: in64(response), noise_power: in64(noisePower), signal_power: in64(signalPower),
		std_dev: in64(stdDev), out: out64(out), out_std_dev: out64(outStdDev), scratch: out64(scratch),
	}
	return failure(C.rm_hepspectral_wiener_deconvolve_u(args, &d), &d)
}

// ptr32 gives the address of the first element of s, or nil for an empty slice.
func ptr32(s []float32) *C.float {
	return (*C.float)(unsafe.Pointer(unsafe.SliceData(s)))
}

// in32 is the read-only slice shape of the C library.
func in32(s []float32) C.Input32 { return C.Input32{data: ptr32(s), len: C.size_t(len(s))} }

// out32 is the writable slice shape. The staging buffer has the same size.
func out32(s []float32) C.Output32 {
	return C.Output32{data: ptr32(s), staging: ptr32(make([]float32, len(s))), len: C.size_t(len(s))}
}

// tri32 is the shape of a list of three-component vectors.
func tri32(s [][3]float32) C.Triples32 {
	return C.Triples32{
		data: (*[3]C.float)(unsafe.Pointer(unsafe.SliceData(s))),
		len:  C.size_t(len(s)),
	}
}

func par32(p hepspectral.Langaus[float32]) C.Langaus32 {
	return C.Langaus32{location: C.float(p.Location), width: C.float(p.Width), sigma: C.float(p.Sigma)}
}

func lim32(l *hepspectral.InversionLimits[float32]) C.Limits32 {
	return C.Limits32{tolerance: C.float(l.Tolerance), t_max: C.float(l.TMax), max_panels: C.size_t(l.MaxPanels)}
}

func inv32(r C.Inverted32) hepspectral.Inverted[float32] {
	return hepspectral.Inverted[float32]{Value: float32(r.value), Error: float32(r.error)}
}

// LangausPdfF32 is the Rust function langaus_pdf_f32.
func LangausPdfF32(x float32, p hepspectral.Langaus[float32]) (float32, error) {
	var r C.float
	var d C.Detail
	st := C.rm_hepspectral_langaus_pdf_f32(C.LangausPdf32{x: C.float(x), parameters: par32(p), result: &r}, &d)
	return float32(r), failure(st, &d)
}

// LangausCdfF32 is the Rust function langaus_cdf_f32.
func LangausCdfF32(x float32, p hepspectral.Langaus[float32]) (float32, error) {
	var r C.float
	var d C.Detail
	st := C.rm_hepspectral_langaus_cdf_f32(C.LangausCdf32{x: C.float(x), parameters: par32(p), result: &r}, &d)
	return float32(r), failure(st, &d)
}

// LangausPdfUF32 is the Rust function langaus_pdf_u_f32.
func LangausPdfUF32(x float32, p, stdDev hepspectral.Langaus[float32]) (value, uncertainty float32, err error) {
	var r C.Pair32
	var d C.Detail
	args := C.LangausPdfU32{x: C.float(x), parameters: par32(p), std_dev: par32(stdDev), result: &r}
	err = failure(C.rm_hepspectral_langaus_pdf_u_f32(args, &d), &d)
	return float32(r.first), float32(r.second), err
}

// LangausCdfUF32 is the Rust function langaus_cdf_u_f32.
func LangausCdfUF32(x float32, p, stdDev hepspectral.Langaus[float32]) (value, uncertainty float32, err error) {
	var r C.Pair32
	var d C.Detail
	args := C.LangausCdfU32{x: C.float(x), parameters: par32(p), std_dev: par32(stdDev), result: &r}
	err = failure(C.rm_hepspectral_langaus_cdf_u_f32(args, &d), &d)
	return float32(r.first), float32(r.second), err
}

// LangausModeF32 is the Rust function langaus_mode_f32.
func LangausModeF32(p hepspectral.Langaus[float32]) (float32, error) {
	var r C.float
	var d C.Detail
	st := C.rm_hepspectral_langaus_mode_f32(C.LangausMode32{parameters: par32(p), result: &r}, &d)
	return float32(r), failure(st, &d)
}

// FoxWolframF32 is the Rust function fox_wolfram_f32.
func FoxWolframF32(momenta [][3]float32, out []float32) error {
	var d C.Detail
	return failure(C.rm_hepspectral_fox_wolfram_f32(C.FoxWolfram32{momenta: tri32(momenta), out: out32(out)}, &d), &d)
}

// FoxWolframUF32 is the Rust function fox_wolfram_u_f32.
func FoxWolframUF32(momenta, stdDev [][3]float32, out, outStdDev []float32) error {
	var d C.Detail
	args := C.FoxWolframU32{momenta: tri32(momenta), std_dev: tri32(stdDev), out: out32(out), out_std_dev: out32(outStdDev)}
	return failure(C.rm_hepspectral_fox_wolfram_u_f32(args, &d), &d)
}

// JetImageFilterF32 is the Rust function jet_image_filter_f32.
func JetImageFilterF32(image []float32, shape [2]int, kernel []float32, kernelShape [2]int, out, scratch []float32) error {
	var d C.Detail
	args := C.JetImageFilter32{
		image: in32(image), shape: dims(shape), kernel: in32(kernel), kernel_shape: dims(kernelShape),
		out: out32(out), scratch: out32(scratch),
	}
	return failure(C.rm_hepspectral_jet_image_filter_f32(args, &d), &d)
}

// JetImageFilterUF32 is the Rust function jet_image_filter_u_f32.
func JetImageFilterUF32(image, stdDev []float32, shape [2]int, kernel []float32, kernelShape [2]int, out, outStdDev, scratch []float32) error {
	var d C.Detail
	args := C.JetImageFilterU32{
		image: in32(image), std_dev: in32(stdDev), shape: dims(shape), kernel: in32(kernel), kernel_shape: dims(kernelShape),
		out: out32(out), out_std_dev: out32(outStdDev), scratch: out32(scratch),
	}
	return failure(C.rm_hepspectral_jet_image_filter_u_f32(args, &d), &d)
}

// DensityAtF32 is the Rust function density_at_f32. A panic of phi stops the
// integration and the panic then goes on in the caller.
func DensityAtF32(phi func(float32) (float32, float32), x float32, limits *hepspectral.InversionLimits[float32]) (hepspectral.Inverted[float32], error) {
	if phi == nil || limits == nil {
		return hepspectral.Inverted[float32]{}, nullArgument("phi", "a callback and limits are required")
	}
	var r C.Inverted32
	var d C.Detail
	cb := &callback{phi: func(t float64) (float64, float64) {
		re, im := phi(float32(t))
		return float64(re), float64(im)
	}}
	cb.run(func(ctx unsafe.Pointer) {
		args := C.DensityAt32{phi: C.Phi32(C.goPhi32), context: ctx, x: C.float(x), limits: lim32(limits), result: &r}
		cb.status = C.rm_hepspectral_density_at_f32(args, &d)
	})
	return inv32(r), failure(cb.status, &d)
}

// DistributionAtF32 is the Rust function distribution_at_f32.
func DistributionAtF32(phi func(float32) (float32, float32), x float32, limits *hepspectral.InversionLimits[float32]) (hepspectral.Inverted[float32], error) {
	if phi == nil || limits == nil {
		return hepspectral.Inverted[float32]{}, nullArgument("phi", "a callback and limits are required")
	}
	var r C.Inverted32
	var d C.Detail
	cb := &callback{phi: func(t float64) (float64, float64) {
		re, im := phi(float32(t))
		return float64(re), float64(im)
	}}
	cb.run(func(ctx unsafe.Pointer) {
		args := C.DistributionAt32{phi: C.Phi32(C.goPhi32), context: ctx, x: C.float(x), limits: lim32(limits), result: &r}
		cb.status = C.rm_hepspectral_distribution_at_f32(args, &d)
	})
	return inv32(r), failure(cb.status, &d)
}

// CompoundPoissonScratchLenF32 is the Rust function compound_poisson_scratch_len_f32.
func CompoundPoissonScratchLenF32(n, singleLen int) (int, error) {
	var r C.size_t
	var d C.Detail
	args := C.CompoundPoissonScratchLen32{n: C.size_t(n), single_len: C.size_t(singleLen), result: &r}
	return int(r), failure(C.rm_hepspectral_compound_poisson_scratch_len_f32(args, &d), &d)
}

// CompoundPoissonF32 is the Rust function compound_poisson_f32.
func CompoundPoissonF32(mean float32, single, out, scratch []float32) error {
	var d C.Detail
	args := C.CompoundPoisson32{mean: C.float(mean), single: in32(single), out: out32(out), scratch: out32(scratch)}
	return failure(C.rm_hepspectral_compound_poisson_f32(args, &d), &d)
}

// CompoundPoissonPanjerF32 is the Rust function compound_poisson_panjer_f32.
func CompoundPoissonPanjerF32(mean float32, single, out []float32) error {
	var d C.Detail
	args := C.CompoundPoissonPanjer32{mean: C.float(mean), single: in32(single), out: out32(out)}
	return failure(C.rm_hepspectral_compound_poisson_panjer_f32(args, &d), &d)
}

// CompoundPoissonUF32 is the Rust function compound_poisson_u_f32.
func CompoundPoissonUF32(mean float32, single []float32, stdMean float32, stdSingle, out, outStdDev, scratch []float32) error {
	var d C.Detail
	args := C.CompoundPoissonU32{
		mean: C.float(mean), single: in32(single), std_mean: C.float(stdMean), std_single: in32(stdSingle),
		out: out32(out), out_std_dev: out32(outStdDev), scratch: out32(scratch),
	}
	return failure(C.rm_hepspectral_compound_poisson_u_f32(args, &d), &d)
}

// OptimalFilterF32 is the Rust function optimal_filter_f32.
func OptimalFilterF32(pulse, slope, covariance, amplitudeWeights, timeWeights, work []float32) (float32, float32, error) {
	var r C.Pair32
	var d C.Detail
	args := C.OptimalFilter32{
		pulse: in32(pulse), slope: in32(slope), covariance: in32(covariance),
		amplitude_weights: out32(amplitudeWeights), time_weights: out32(timeWeights), work: out32(work), result: &r,
	}
	err := failure(C.rm_hepspectral_optimal_filter_f32(args, &d), &d)
	return float32(r.first), float32(r.second), err
}

// ApplyFilterF32 is the Rust function apply_filter_f32.
func ApplyFilterF32(samples, amplitudeWeights, timeWeights []float32) (float32, float32, error) {
	var r C.Pair32
	var d C.Detail
	args := C.ApplyFilter32{
		samples: in32(samples), amplitude_weights: in32(amplitudeWeights), time_weights: in32(timeWeights), result: &r,
	}
	err := failure(C.rm_hepspectral_apply_filter_f32(args, &d), &d)
	return float32(r.first), float32(r.second), err
}

// ApplyFilterUF32 is the Rust function apply_filter_u_f32.
func ApplyFilterUF32(samples, amplitudeWeights, timeWeights, stdDev []float32) (amp, tm, ampStd, tmStd float32, err error) {
	var r C.Quad32
	var d C.Detail
	args := C.ApplyFilterU32{
		samples: in32(samples), amplitude_weights: in32(amplitudeWeights), time_weights: in32(timeWeights),
		std_dev: in32(stdDev), result: &r,
	}
	err = failure(C.rm_hepspectral_apply_filter_u_f32(args, &d), &d)
	return float32(r.value.first), float32(r.value.second), float32(r.std_dev.first), float32(r.std_dev.second), err
}

// SmearScratchLenF32 is the Rust function smear_scratch_len_f32.
func SmearScratchLenF32(n int, step, resolution float32) (int, error) {
	var r C.size_t
	var d C.Detail
	args := C.SmearScratchLen32{n: C.size_t(n), step: C.float(step), resolution: C.float(resolution), result: &r}
	return int(r), failure(C.rm_hepspectral_smear_scratch_len_f32(args, &d), &d)
}

// SmearKernelScratchLenF32 is the Rust function smear_kernel_scratch_len_f32.
func SmearKernelScratchLenF32(n, kernelLen int) (int, error) {
	var r C.size_t
	var d C.Detail
	args := C.SmearKernelScratchLen32{n: C.size_t(n), kernel_len: C.size_t(kernelLen), result: &r}
	return int(r), failure(C.rm_hepspectral_smear_kernel_scratch_len_f32(args, &d), &d)
}

// SmearF32 is the Rust function smear_f32.
func SmearF32(density []float32, step, resolution float32, out, scratch []float32) error {
	var d C.Detail
	args := C.Smear32{density: in32(density), step: C.float(step), resolution: C.float(resolution), out: out32(out), scratch: out32(scratch)}
	return failure(C.rm_hepspectral_smear_f32(args, &d), &d)
}

// SmearKernelF32 is the Rust function smear_kernel_f32.
func SmearKernelF32(density, kernel, out, scratch []float32) error {
	var d C.Detail
	args := C.SmearKernel32{density: in32(density), kernel: in32(kernel), out: out32(out), scratch: out32(scratch)}
	return failure(C.rm_hepspectral_smear_kernel_f32(args, &d), &d)
}

// SmearUF32 is the Rust function smear_u_f32.
func SmearUF32(density, stdDev []float32, step, resolution float32, out, outStdDev, scratch []float32) error {
	var d C.Detail
	args := C.SmearU32{
		density: in32(density), std_dev: in32(stdDev), step: C.float(step), resolution: C.float(resolution),
		out: out32(out), out_std_dev: out32(outStdDev), scratch: out32(scratch),
	}
	return failure(C.rm_hepspectral_smear_u_f32(args, &d), &d)
}

// SmearKernelUF32 is the Rust function smear_kernel_u_f32.
func SmearKernelUF32(density, stdDev, kernel, out, outStdDev, scratch []float32) error {
	var d C.Detail
	args := C.SmearKernelU32{
		density: in32(density), std_dev: in32(stdDev), kernel: in32(kernel),
		out: out32(out), out_std_dev: out32(outStdDev), scratch: out32(scratch),
	}
	return failure(C.rm_hepspectral_smear_kernel_u_f32(args, &d), &d)
}

// TransverseMomentumF32 is the Rust function transverse_momentum_f32. A panic of f
// stops the sum and the panic then goes on in the caller.
func TransverseMomentumF32(f func(float32) float32, q, step float32, terms int) (hepspectral.Inverted[float32], error) {
	if f == nil {
		return hepspectral.Inverted[float32]{}, nullArgument("f", "a callback is required")
	}
	var r C.Inverted32
	var d C.Detail
	cb := &callback{f: func(t float64) float64 { return float64(f(float32(t))) }}
	cb.run(func(ctx unsafe.Pointer) {
		args := C.TransverseMomentum32{
			f: C.Integrand32(C.goIntegrand32), context: ctx, q: C.float(q), step: C.float(step), terms: C.size_t(terms), result: &r,
		}
		cb.status = C.rm_hepspectral_transverse_momentum_f32(args, &d)
	})
	return inv32(r), failure(cb.status, &d)
}

// BeamTuneF32 is the Rust function beam_tune_f32.
func BeamTuneF32(turns, work []float32) (float32, error) {
	var r C.float
	var d C.Detail
	st := C.rm_hepspectral_beam_tune_f32(C.BeamTune32{turns: in32(turns), work: out32(work), result: &r}, &d)
	return float32(r), failure(st, &d)
}

// BeamTuneUF32 is the Rust function beam_tune_u_f32.
func BeamTuneUF32(turns, stdDev, work []float32) (float32, float32, error) {
	var r C.Pair32
	var d C.Detail
	args := C.BeamTuneU32{turns: in32(turns), std_dev: in32(stdDev), work: out32(work), result: &r}
	err := failure(C.rm_hepspectral_beam_tune_u_f32(args, &d), &d)
	return float32(r.first), float32(r.second), err
}

// WienerDeconvolveF32 is the Rust function wiener_deconvolve_f32.
func WienerDeconvolveF32(data, response, noisePower, signalPower, out, scratch []float32) error {
	var d C.Detail
	args := C.WienerDeconvolve32{
		data: in32(data), response: in32(response), noise_power: in32(noisePower), signal_power: in32(signalPower),
		out: out32(out), scratch: out32(scratch),
	}
	return failure(C.rm_hepspectral_wiener_deconvolve_f32(args, &d), &d)
}

// WienerDeconvolveUF32 is the Rust function wiener_deconvolve_u_f32.
func WienerDeconvolveUF32(data, response, noisePower, signalPower, stdDev, out, outStdDev, scratch []float32) error {
	var d C.Detail
	args := C.WienerDeconvolveU32{
		data: in32(data), response: in32(response), noise_power: in32(noisePower), signal_power: in32(signalPower),
		std_dev: in32(stdDev), out: out32(out), out_std_dev: out32(outStdDev), scratch: out32(scratch),
	}
	return failure(C.rm_hepspectral_wiener_deconvolve_u_f32(args, &d), &d)
}
