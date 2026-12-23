package hepspectral

import "math"

// Langaus holds the parameters of a Landau density with Gaussian resolution
// (Rust Langaus). Location is the location of the standard Landau variable,
// not its most probable value; use LangausMode for the latter.
type Langaus[T Float] struct {
	// Location is the location parameter, in the unit of x.
	Location T
	// Width is the scale of the Landau law, in the unit of x. It is above 0.
	Width T
	// Sigma is the Gaussian resolution, in the unit of x. It is not negative.
	Sigma T
}

func langausBad(name, reason string) error {
	return &InvalidInputError{Name: name, Reason: reason}
}

func langausCheck[T Float](p Langaus[T]) error {
	if !isFinite(p.Location) {
		return langausBad("location", "must be finite")
	}
	if !(isFinite(p.Width) && p.Width > 0) {
		return langausBad("width", "must be finite and positive")
	}
	if !(isFinite(p.Sigma) && p.Sigma >= 0) {
		return langausBad("sigma", "must be finite and not negative")
	}
	return nil
}

// langausParts are the density, the distribution and three derivatives.
type langausParts struct{ pdf, cdf, dx, ds, cs float64 }

func (q langausParts) finite() bool {
	for _, v := range [5]float64{q.pdf, q.cdf, q.dx, q.ds, q.cs} {
		if math.IsInf(v, 0) || math.IsNaN(v) {
			return false
		}
	}
	return true
}

func langausFinite(q langausParts) (langausParts, error) {
	if !q.finite() {
		return q, &OverflowError{Function: "langaus"}
	}
	return q, nil
}

// langausContour gives the direction (dr, di), the shift and the scale of the
// integration contour.
func langausContour(x, s float64) (dr, di, shift, scale float64) {
	if x >= 0.0 {
		sin, cos := math.Sincos(math.Pi / 8)
		return cos, -sin, 0.0, math.Max(math.Max(x, s), 1.0)
	}
	logA := -x - 1.0
	if s > 0.0 {
		logA = math.Min(logA, math.Log(1.0-x)-2.0*math.Log(s))
	}
	for range 20 {
		term := float64(s*math.Exp(logA)) * s
		logA -= (logA + 1.0 + x + term) / (1.0 + term)
	}
	a := math.Exp(logA)
	return 1.0, 0.0, a, math.Sqrt(1.0/a + float64(s*s))
}

// langausSample is the integrand at the point t of the contour.
func langausSample(x, s float64, re, im, dtRe, dtIm float64) langausParts {
	logR := math.Log(math.Hypot(re, im))
	angle := math.Atan2(im, re)
	stRe := s * re
	stIm := s * im
	exponent := float64(-(math.Pi/2)*re) + float64(im*(logR+x)) + float64(re*angle) -
		0.5*(float64(stRe*stRe)-float64(stIm*stIm))
	amplitude := math.Exp(exponent)
	phase := float64(-(math.Pi/2)*im) - float64(re*(logR+x)) + float64(im*angle) - float64(stRe*stIm)
	sin, cos := math.Sincos(phase)
	wr := amplitude * (float64(cos*dtRe) - float64(sin*dtIm))
	wi := amplitude * (float64(sin*dtRe) + float64(cos*dtIm))
	norm := float64(re*re) + float64(im*im)
	return langausParts{
		pdf: wr,
		cdf: -(float64(wi*re) - float64(wr*im)) / norm,
		dx:  float64(im*wr) + float64(re*wi),
		ds:  -s * (float64((float64(re*re)-float64(im*im))*wr) - float64(float64(2.0*re)*im*wi)),
		cs:  s * (float64(re*wi) + float64(im*wr)),
	}
}

// langausStandard is the standard Landau law with the resolution s at x.
func langausStandard(x, s float64) langausParts {
	if x < -40.0*(1.0+s) {
		return langausParts{}
	}
	dr, di, shift, scale := langausContour(x, s)
	var r langausParts
	const h = 0.025
	for k := range 2000 {
		v := float64(k)*h - 44.0
		radius := math.Exp(v) / scale
		dtRe, dtIm := dr*radius, di*radius
		q := langausSample(x, s, dtRe, dtIm+shift, dtRe, dtIm)
		r.pdf += q.pdf
		r.cdf += q.cdf
		r.dx += q.dx
		r.ds += q.ds
		r.cs += q.cs
	}
	r.pdf = math.Max(r.pdf*h/math.Pi, 0.0)
	offset := 0.0
	if x >= 0.0 {
		offset = 0.625
	}
	r.cdf = math.Min(math.Max(r.cdf*h/math.Pi+offset, 0.0), 1.0)
	r.dx = r.dx * h / math.Pi
	r.ds = r.ds * h / math.Pi
	r.cs = r.cs * h / math.Pi
	return r
}

func langausEvaluate[T Float](x T, p Langaus[T]) (langausParts, error) {
	if err := langausCheck(p); err != nil {
		return langausParts{}, err
	}
	if !isFinite(x) {
		return langausParts{}, langausBad("x", "must be finite")
	}
	z := (float64(x) - float64(p.Location)) / float64(p.Width)
	s := float64(p.Sigma) / float64(p.Width)
	if math.IsInf(z, 0) || math.IsNaN(z) || math.IsInf(s, 0) || math.IsNaN(s) {
		return langausParts{}, &OverflowError{Function: "langaus"}
	}
	return langausFinite(langausStandard(z, s))
}

// LangausPdf is the Rust function langaus_pdf. It gives the density of the
// Landau law with Gaussian resolution at x, from its characteristic function:
// f(x) = standard((x - Location) / Width, Sigma / Width) / Width. The unit is
// the inverse of the unit of x.
//
// Errors: *InvalidInputError named "location", "width", "sigma" or "x" for a
// value that is not finite or out of range; *OverflowError when the value does
// not fit.
func LangausPdf[T Float](x T, parameters Langaus[T]) (T, error) {
	q, err := langausEvaluate(x, parameters)
	if err != nil {
		return 0, err
	}
	value := fromF64[T](q.pdf / float64(parameters.Width))
	if !isFinite(value) {
		return 0, &OverflowError{Function: "langaus_pdf"}
	}
	return value, nil
}

// LangausCdf is the Rust function langaus_cdf. It gives the probability below
// x of the Landau law with Gaussian resolution. The value has no unit.
//
// Errors: as for LangausPdf.
func LangausCdf[T Float](x T, parameters Langaus[T]) (T, error) {
	q, err := langausEvaluate(x, parameters)
	if err != nil {
		return 0, err
	}
	return fromF64[T](q.cdf), nil
}

func langausUncertainty[T Float](x T, p, sd Langaus[T], density bool) (T, error) {
	for _, v := range [3]T{sd.Location, sd.Width, sd.Sigma} {
		if !(isFinite(v) && v >= 0) {
			return 0, langausBad("std_dev", "each field must be finite and not negative")
		}
	}
	if sd.Location == 0 && sd.Width == 0 && sd.Sigma == 0 {
		return 0, nil
	}
	q, err := langausEvaluate(x, p)
	if err != nil {
		return 0, err
	}
	width := float64(p.Width)
	z := (float64(x) - float64(p.Location)) / width
	s := float64(p.Sigma) / width
	var location, scale, sigma float64
	if density {
		location = -q.dx / width / width
		scale = -(q.pdf + float64(z*q.dx) + float64(s*q.ds)) / width / width
		sigma = q.ds / width / width
	} else {
		location = -q.pdf / width
		scale = -(float64(z*q.pdf) + float64(s*q.cs)) / width
		sigma = q.cs / width
	}
	inner := math.Hypot(float64(location*float64(sd.Location)), float64(scale*float64(sd.Width)))
	value := fromF64[T](math.Hypot(inner, float64(sigma*float64(sd.Sigma))))
	if !isFinite(value) {
		return 0, &OverflowError{Function: "langaus uncertainty"}
	}
	return value, nil
}

// LangausPdfU is the Rust function langaus_pdf_u. It gives the density of
// LangausPdf and its first-order standard uncertainty for independent
// parameters. stdDev holds the errors of Location, Width and Sigma in their
// own units; x is exact. The value has the same bits as LangausPdf. Zero
// errors give zero uncertainty. The unit of both is the inverse of the unit
// of x.
//
// Errors: the errors of LangausPdf, or *InvalidInputError named "std_dev" for
// a negative or non-finite field; *OverflowError if the uncertainty does not
// fit.
func LangausPdfU[T Float](x T, parameters, stdDev Langaus[T]) (value, uncertainty T, err error) {
	value, err = LangausPdf(x, parameters)
	if err != nil {
		return 0, 0, err
	}
	uncertainty, err = langausUncertainty(x, parameters, stdDev, true)
	if err != nil {
		return 0, 0, err
	}
	return value, uncertainty, nil
}

// LangausCdfU is the Rust function langaus_cdf_u. It gives the distribution
// of LangausCdf and its first-order uncertainty, with the rules of
// LangausPdfU. The values have no unit.
//
// Errors: the errors of LangausCdf and LangausPdfU.
func LangausCdfU[T Float](x T, parameters, stdDev Langaus[T]) (value, uncertainty T, err error) {
	value, err = LangausCdf(x, parameters)
	if err != nil {
		return 0, 0, err
	}
	uncertainty, err = langausUncertainty(x, parameters, stdDev, false)
	if err != nil {
		return 0, 0, err
	}
	return value, uncertainty, nil
}

// LangausMode is the Rust function langaus_mode. It gives the most probable
// value, the position of the peak of the curve, in the unit of Location. It
// finds the zero of the density derivative by bisection. The standard pure
// Landau mode lies below zero.
//
// Errors: the parameter errors of LangausPdf, or *OverflowError if the
// standardized resolution or the result does not fit.
func LangausMode[T Float](parameters Langaus[T]) (T, error) {
	if err := langausCheck(parameters); err != nil {
		return 0, err
	}
	s := float64(parameters.Sigma) / float64(parameters.Width)
	if math.IsInf(s, 0) || math.IsNaN(s) {
		return 0, &OverflowError{Function: "langaus_mode"}
	}
	lo := -1.0
	hi := 2.0 + float64(math.Log(1.0+s)*2.0)
	for range 48 {
		mid := lo + float64((hi-lo)*0.5)
		q, err := langausFinite(langausStandard(mid, s))
		if err != nil {
			return 0, err
		}
		if q.dx > 0.0 {
			lo = mid
		} else {
			hi = mid
		}
	}
	result := fromF64[T](float64(parameters.Location) + float64(float64(parameters.Width)*(lo+hi))*0.5)
	if !isFinite(result) {
		return 0, &OverflowError{Function: "langaus_mode"}
	}
	return result, nil
}
