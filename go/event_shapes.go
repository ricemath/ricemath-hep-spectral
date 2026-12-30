package hepspectral

// Event shapes: the Go port of src/event_shapes/mod.rs. Each shape follows
// from its definition. Momenta are [px, py, pz] in one unit; each result has
// no unit, except the isotropy (radians).

import "math"

// MaxThrustParticles is the most particles that ComputeThrust accepts.
const MaxThrustParticles = 24

// MaxRingPoints is the most ring points that EventIsotropy accepts.
const MaxRingPoints = 1 << 16

// Thrust is the result of ComputeThrust: the thrust, major and minor values with their axes.
type Thrust[T Float] struct {
	Thrust    T
	Axis      [3]T
	Major     T
	MajorAxis [3]T
	Minor     T
	MinorAxis [3]T
}

// Sphericity is the result of ComputeSphericity.
type Sphericity[T Float] struct {
	Sphericity  T
	Aplanarity  T
	Eigenvalues [3]T
}

// LinearTensor is the result of ComputeLinearTensor: C, D and the eigenvalues.
type LinearTensor[T Float] struct {
	C           T
	D           T
	Eigenvalues [3]T
}

// RingMetric is the ground distance of the isotropy. Only RingMetricArc exists.
type RingMetric int

// RingMetricArc is the arc length on the ring (the default).
const RingMetricArc RingMetric = 0

func esBad(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

func esAbs[T Float](x T) T {
	if x < 0 {
		return -x
	}
	return x
}

func esDot[T Float](a, b [3]T) T { return T(T(a[0]*b[0])+T(a[1]*b[1])) + T(a[2]*b[2]) }

func esAdd[T Float](a, b [3]T) [3]T { return [3]T{a[0] + b[0], a[1] + b[1], a[2] + b[2]} }

func esScale[T Float](a [3]T, k T) [3]T { return [3]T{a[0] * k, a[1] * k, a[2] * k} }

func esCross[T Float](a, b [3]T) [3]T {
	return [3]T{
		T(a[1]*b[2]) - T(a[2]*b[1]),
		T(a[2]*b[0]) - T(a[0]*b[2]),
		T(a[0]*b[1]) - T(a[1]*b[0]),
	}
}

func esLen[T Float](a [3]T) T { return hypot(hypot(a[0], a[1]), a[2]) }

func esUnitOf[T Float](momenta [][3]T) (T, error) {
	if len(momenta) == 0 {
		return 0, &LengthError{Name: "momenta", Expected: 1, Found: 0}
	}
	var top T
	for _, p := range momenta {
		for _, x := range p {
			if !isFinite(x) {
				return 0, esBad("momenta", "must be finite and not all zero")
			}
			if esAbs(x) > top {
				top = esAbs(x)
			}
		}
	}
	if top > 0 {
		return top, nil
	}
	return 0, esBad("momenta", "must be finite and not all zero")
}

func esCheckDeviations[T Float](momenta, stdDev [][3]T) error {
	if len(stdDev) != len(momenta) {
		return &LengthError{Name: "std_dev", Expected: len(momenta), Found: len(stdDev)}
	}
	for _, s := range stdDev {
		for _, x := range s {
			if !isFinite(x) || x < 0 {
				return esBad("std_dev", "must be finite and not negative")
			}
		}
	}
	return nil
}

func esBestSigns[T Float](n int, vector func(int) [3]T) uint32 {
	two := fromF64[T](2)
	var sum [3]T
	for j := 0; j < n; j++ {
		sum = esAdd(sum, vector(j))
	}
	best, bestMask, mask := esDot(sum, sum), uint32(0), uint32(0)
	var steps uint32
	if n > 1 {
		steps = 1 << uint(n-1)
	}
	for step := uint32(1); step < steps; step++ {
		j := 0
		for (step>>uint(j))&1 == 0 {
			j++
		}
		k := -two
		if (mask>>uint(j))&1 == 1 {
			k = two
		}
		sum = esAdd(sum, esScale(vector(j), k))
		mask ^= 1 << uint(j)
		if size := esDot(sum, sum); size > best {
			best, bestMask = size, mask
		}
	}
	return bestMask
}

func esSignedSum[T Float](n int, mask uint32, vector func(int) [3]T) [3]T {
	var sum [3]T
	for j := 0; j < n; j++ {
		k := T(1)
		if j < 32 && (mask>>uint(j))&1 == 1 {
			k = -1
		}
		sum = esAdd(sum, esScale(vector(j), k))
	}
	return sum
}

func esUnitVector[T Float](a [3]T) ([3]T, bool) {
	size := esLen(a)
	if size > 0 {
		return esScale(a, 1/size), true
	}
	return a, false
}

func esPerpendicular[T Float](a [3]T) [3]T {
	var helper [3]T
	switch {
	case esAbs(a[0]) <= esAbs(a[1]) && esAbs(a[0]) <= esAbs(a[2]):
		helper = [3]T{1, 0, 0}
	case esAbs(a[1]) <= esAbs(a[2]):
		helper = [3]T{0, 1, 0}
	default:
		helper = [3]T{0, 0, 1}
	}
	if u, ok := esUnitVector(esCross(a, helper)); ok {
		return u
	}
	return [3]T{1, 0, 0}
}

type esSearch[T Float] struct {
	result Thrust[T]
	mask   uint32
	total  T
}

func esSearchThrust[T Float](momenta [][3]T) (esSearch[T], error) {
	var none esSearch[T]
	unit, err := esUnitOf(momenta)
	if err != nil {
		return none, err
	}
	if len(momenta) > MaxThrustParticles {
		return none, esBad("momenta", "has more than 24 particles")
	}
	n := len(momenta)
	p := func(j int) [3]T { return esScale(momenta[j], 1/unit) }
	var total T
	for j := 0; j < n; j++ {
		total += esLen(p(j))
	}
	mask := esBestSigns(n, p)
	sum := esSignedSum(n, mask, p)
	axis, ok := esUnitVector(sum)
	if !ok {
		axis = [3]T{0, 0, 1}
	}
	flat := func(j int) [3]T {
		q := p(j)
		return esAdd(q, esScale(axis, -esDot(q, axis)))
	}
	maskMajor := esBestSigns(n, flat)
	sumMajor := esSignedSum(n, maskMajor, flat)
	majorAxis, ok := esUnitVector(sumMajor)
	if !ok {
		majorAxis = esPerpendicular(axis)
	}
	minorAxis := esCross(axis, majorAxis)
	var minor T
	for j := 0; j < n; j++ {
		minor += esAbs(esDot(p(j), minorAxis))
	}
	return esSearch[T]{
		result: Thrust[T]{
			Thrust: esLen(sum) / total, Axis: axis,
			Major: esLen(sumMajor) / total, MajorAxis: majorAxis,
			Minor: minor / total, MinorAxis: minorAxis,
		},
		mask: mask, total: total,
	}, nil
}

// ComputeThrust is the Rust function thrust: the exact thrust, major and
// minor values and their axes, by a Gray-code search over all sign choices.
// momenta are [px, py, pz] in one unit; the values have no unit.
//
// Errors: *LengthError named "momenta" when momenta is empty;
// *InvalidInputError named "momenta" when a momentum is not finite, all are 0,
// or there are more than MaxThrustParticles (24).
func ComputeThrust[T Float](momenta [][3]T) (Thrust[T], error) {
	found, err := esSearchThrust(momenta)
	return found.result, err
}

// ComputeThrustU is the Rust function thrust_u: the thrust and its
// uncertainty from stdDev, one [px, py, pz] item for each momentum.
//
// Errors: those of ComputeThrust; *LengthError named "std_dev" when its length
// differs; *InvalidInputError named "std_dev" for a negative or not finite item.
func ComputeThrustU[T Float](momenta, stdDev [][3]T) (Thrust[T], T, error) {
	if err := esCheckDeviations(momenta, stdDev); err != nil {
		return Thrust[T]{}, 0, err
	}
	found, err := esSearchThrust(momenta)
	if err != nil {
		return Thrust[T]{}, 0, err
	}
	unit, _ := esUnitOf(momenta)
	t := found.result.Thrust
	var variance T
	for j, s := range stdDev {
		p := esScale(momenta[j], 1/unit)
		sign := T(1)
		if j < 32 && (found.mask>>uint(j))&1 == 1 {
			sign = -1
		}
		size := esLen(p)
		var toward [3]T
		if size > 0 {
			toward = esScale(p, t/size)
		}
		g := esScale(esAdd(esScale(found.result.Axis, sign), esScale(toward, -1)), 1/found.total)
		parts := [3]T{g[0] * s[0] / unit, g[1] * s[1] / unit, g[2] * s[2] / unit}
		variance += esDot(parts, parts)
	}
	return found.result, sqrt(variance), nil
}

type esMatrix[T Float] [3][3]T

type esPair[T Float] struct {
	value T
	vec   [3]T
}

func esMix[T Float](c T, first [3]T, s T, second [3]T) [3]T {
	return esAdd(esScale(first, c), esScale(second, s))
}

func esJacobi[T Float](a esMatrix[T]) [3]esPair[T] {
	v := esMatrix[T]{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	rotate := func(p, q int) {
		apq := a[p][q]
		if apq == 0 {
			return
		}
		theta := (a[q][q] - a[p][p]) / (apq + apq)
		sign := T(1)
		if theta < 0 {
			sign = -1
		}
		t := sign / (esAbs(theta) + sqrt(T(theta*theta)+1))
		c := 1 / sqrt(T(t*t)+1)
		s := t * c
		for r := range a {
			x, y := a[r][p], a[r][q]
			a[r][p] = T(c*x) - T(s*y)
			a[r][q] = T(s*x) + T(c*y)
		}
		rp, rq := a[p], a[q]
		a[p] = esMix(c, rp, -s, rq)
		a[q] = esMix(c, rq, s, rp)
		vp, vq := v[p], v[q]
		v[p] = esMix(c, vp, -s, vq)
		v[q] = esMix(c, vq, s, vp)
	}
	for i := 0; i < 16; i++ {
		rotate(0, 1)
		rotate(0, 2)
		rotate(1, 2)
	}
	e := [3]esPair[T]{{a[0][0], v[0]}, {a[1][1], v[1]}, {a[2][2], v[2]}}
	if e[0].value < e[1].value {
		e[0], e[1] = e[1], e[0]
	}
	if e[1].value < e[2].value {
		e[1], e[2] = e[2], e[1]
	}
	if e[0].value < e[1].value {
		e[0], e[1] = e[1], e[0]
	}
	return e
}

func esTensor[T Float](momenta [][3]T, unit T, weight func([3]T) T) esMatrix[T] {
	var m esMatrix[T]
	for _, q := range momenta {
		p := esScale(q, 1/unit)
		w := weight(p)
		wp := esScale(p, w)
		rows := [3][3]T{esScale(p, wp[0]), esScale(p, wp[1]), esScale(p, wp[2])}
		m = esMatrix[T]{esAdd(m[0], rows[0]), esAdd(m[1], rows[1]), esAdd(m[2], rows[2])}
	}
	return m
}

func esSphereEigen[T Float](momenta [][3]T) ([3]esPair[T], T, T, error) {
	unit, err := esUnitOf(momenta)
	if err != nil {
		return [3]esPair[T]{}, 0, 0, err
	}
	var quad T
	for _, q := range momenta {
		p := esScale(q, 1/unit)
		quad += esDot(p, p)
	}
	m := esTensor(momenta, unit, func([3]T) T { return 1 / quad })
	return esJacobi(m), quad, unit, nil
}

func esSphericityOf[T Float](e [3]esPair[T]) Sphericity[T] {
	half := fromF64[T](1.5)
	floor := e[2].value
	if floor < 0 {
		floor = 0
	}
	return Sphericity[T]{
		Sphericity:  half * (e[1].value + e[2].value),
		Aplanarity:  half * floor,
		Eigenvalues: [3]T{e[0].value, e[1].value, e[2].value},
	}
}

// ComputeSphericity is the Rust function sphericity: sphericity
// 3 (l2 + l3) / 2, aplanarity 3 l3 / 2 and the eigenvalues of
// sum p_a p_b / sum |p|^2. Momenta are [px, py, pz] in one unit.
//
// Errors: *LengthError named "momenta" when momenta is empty;
// *InvalidInputError named "momenta" when a momentum is not finite or all are 0.
func ComputeSphericity[T Float](momenta [][3]T) (Sphericity[T], error) {
	e, _, _, err := esSphereEigen(momenta)
	if err != nil {
		return Sphericity[T]{}, err
	}
	return esSphericityOf(e), nil
}

// ComputeSphericityU is the Rust function sphericity_u: the result and the
// uncertainties [sphericity, aplanarity] from stdDev (one item for each momentum).
//
// Errors: those of ComputeSphericity and the "std_dev" errors of ComputeThrustU.
func ComputeSphericityU[T Float](momenta, stdDev [][3]T) (Sphericity[T], [2]T, error) {
	if err := esCheckDeviations(momenta, stdDev); err != nil {
		return Sphericity[T]{}, [2]T{}, err
	}
	e, quad, unit, err := esSphereEigen(momenta)
	if err != nil {
		return Sphericity[T]{}, [2]T{}, err
	}
	var varS, varA T
	two, half := fromF64[T](2), fromF64[T](1.5)
	for i, q := range momenta {
		s := stdDev[i]
		p := esScale(q, 1/unit)
		grad := func(k int) [3]T {
			l, v := e[k].value, e[k].vec
			return esScale(esAdd(esScale(v, esDot(v, p)), esScale(p, -l)), two/quad)
		}
		part := func(g [3]T) T {
			x := [3]T{g[0] * s[0], g[1] * s[1], g[2] * s[2]}
			return T(T(half*half)*esDot(x, x)) / T(unit*unit)
		}
		varS += part(grad(0))
		varA += part(grad(2))
	}
	return esSphericityOf(e), [2]T{sqrt(varS), sqrt(varA)}, nil
}

func esLinearEigen[T Float](momenta [][3]T) ([3]esPair[T], T, T, error) {
	unit, err := esUnitOf(momenta)
	if err != nil {
		return [3]esPair[T]{}, 0, 0, err
	}
	var total T
	for _, q := range momenta {
		total += esLen(esScale(q, 1/unit))
	}
	m := esTensor(momenta, unit, func(p [3]T) T {
		size := esLen(p)
		if size > 0 {
			return 1 / T(size*total)
		}
		return 0
	})
	return esJacobi(m), total, unit, nil
}

func esLinearOf[T Float](e [3]esPair[T]) LinearTensor[T] {
	a, b, c := e[0].value, e[1].value, e[2].value
	return LinearTensor[T]{
		C:           fromF64[T](3) * (T(a*b) + T(a*c) + T(b*c)),
		D:           T(T(fromF64[T](27)*a)*b) * c,
		Eigenvalues: [3]T{a, b, c},
	}
}

// ComputeLinearTensor is the Rust function linear_tensor: C = 3 (m1 m2 + m1 m3 + m2 m3),
// D = 27 m1 m2 m3 and the eigenvalues m of sum p_a p_b / |p| / sum |p|.
//
// Errors: as ComputeSphericity.
func ComputeLinearTensor[T Float](momenta [][3]T) (LinearTensor[T], error) {
	e, _, _, err := esLinearEigen(momenta)
	if err != nil {
		return LinearTensor[T]{}, err
	}
	return esLinearOf(e), nil
}

// ComputeLinearTensorU is the Rust function linear_tensor_u: the result and
// the uncertainties [C, D] from stdDev (one item for each momentum).
//
// Errors: as ComputeSphericityU.
func ComputeLinearTensorU[T Float](momenta, stdDev [][3]T) (LinearTensor[T], [2]T, error) {
	if err := esCheckDeviations(momenta, stdDev); err != nil {
		return LinearTensor[T]{}, [2]T{}, err
	}
	e, total, unit, err := esLinearEigen(momenta)
	if err != nil {
		return LinearTensor[T]{}, [2]T{}, err
	}
	value := esLinearOf(e)
	a, b, c := e[0].value, e[1].value, e[2].value
	three, two, k27 := fromF64[T](3), fromF64[T](2), fromF64[T](27)
	dc := [3]T{three * (b + c), three * (a + c), three * (a + b)}
	dd := [3]T{T(k27*b) * c, T(k27*a) * c, T(k27*a) * b}
	var varC, varD T
	for i, q := range momenta {
		s := stdDev[i]
		p := esScale(q, 1/unit)
		size := esLen(p)
		if size <= 0 {
			continue
		}
		var gc, gd [3]T
		for k, pair := range e {
			vp := esDot(pair.vec, p)
			first := esScale(pair.vec, T(two*vp)/size)
			second := esScale(p, -T(vp*vp)/T(T(size*size)*size)-pair.value/size)
			g := esScale(esAdd(first, second), 1/total)
			gc = esAdd(gc, esScale(g, dc[k]))
			gd = esAdd(gd, esScale(g, dd[k]))
		}
		part := func(g [3]T) T {
			x := [3]T{g[0] * s[0], g[1] * s[1], g[2] * s[2]}
			return esDot(x, x) / T(unit*unit)
		}
		varC += part(gc)
		varD += part(gd)
	}
	return value, [2]T{sqrt(varC), sqrt(varD)}, nil
}

// esSortedFlow fills angles and weights with the angle and the weight of each
// momentum that has a transverse part, sorted by angle; the weights sum to 1.
// It returns the used part of both slices.
func esSortedFlow[T Float](momenta [][3]T, top T, angles, weights []T) ([]T, []T) {
	twoPi := fromF64[T](2 * math.Pi)
	count := 0
	var sum T
	for _, p := range momenta {
		w := hypot(p[0], p[1]) / top
		if w <= 0 {
			continue
		}
		phi := atan2(p[1], p[0])
		if phi < 0 {
			phi += twoPi
		}
		angles[count], weights[count] = phi, w
		sum += w
		for j := count; j > 0 && angles[j-1] > angles[j]; j-- {
			angles[j-1], angles[j] = angles[j], angles[j-1]
			weights[j-1], weights[j] = weights[j], weights[j-1]
		}
		count++
	}
	angles, weights = angles[:count], weights[:count]
	for i := range weights {
		weights[i] /= sum
	}
	return angles, weights
}

// EventIsotropyWorkLen is the length that the work slice of EventIsotropy needs: 2 * particles.
// Counts above the largest int divided by two saturate at the largest int.
func EventIsotropyWorkLen(particles int) int {
	maxInt := int(^uint(0) >> 1)
	if particles > maxInt/2 {
		return maxInt
	}
	return particles * 2
}

func esSweep[T Float](angles, weights []T, ring uint32, visit func(value, length T)) {
	twoPi := fromF64[T](2 * math.Pi)
	m := fromF64[T](float64(ring))
	var position, passed, value T
	var k uint32
	i := 0
	for {
		hasEvent, hasPoint := i < len(angles), k < ring
		var event, point T
		if hasEvent {
			event = angles[i]
		}
		if hasPoint {
			point = T(twoPi*fromF64[T](float64(k))) / m
		}
		var next T
		var isEvent bool
		switch {
		case hasEvent && hasPoint && event <= point:
			next, isEvent = event, true
		case hasPoint:
			next = point
		case hasEvent:
			next, isEvent = event, true
		default:
			next = twoPi
		}
		if next > position {
			visit(value, next-position)
			position = next
		}
		if !hasEvent && !hasPoint {
			break
		}
		if isEvent {
			passed += weights[i]
			i++
		} else {
			k++
		}
		value = passed - fromF64[T](float64(k))/m
	}
}

// EventIsotropy is the Rust function event_isotropy: the Wasserstein-1
// distance of the transverse momentum flow to a ring of ringPoints equal
// weights, with the arc as ground distance. The result is in radians.
// work has at least EventIsotropyWorkLen(len(momenta)) items; it is scratch space.
// ringPoints is from 1 to MaxRingPoints.
//
// Errors: as ComputeSphericity; *InvalidInputError named "ring_points" when
// ringPoints is out of range; *LengthError named "work" when work is short;
// *InvalidInputError named "momenta" when all transverse momenta are 0.
func EventIsotropy[T Float](momenta [][3]T, ringPoints int, metric RingMetric, work []T) (T, error) {
	_ = metric
	if _, err := esUnitOf(momenta); err != nil {
		return 0, err
	}
	if ringPoints < 1 || ringPoints > MaxRingPoints {
		return 0, esBad("ring_points", "must be from 1 to 65536")
	}
	ring := uint32(ringPoints)
	n := len(momenta)
	if need := EventIsotropyWorkLen(n); len(work) < need {
		return 0, &LengthError{Name: "work", Expected: need, Found: len(work)}
	}
	var top T
	for _, p := range momenta {
		if h := hypot(p[0], p[1]); h > top {
			top = h
		}
	}
	if !isFinite(top) {
		return 0, &OverflowError{Function: "event_isotropy"}
	}
	if top <= 0 {
		return 0, esBad("momenta", "need a transverse momentum that is not 0")
	}
	angles, weights := esSortedFlow(momenta, top, work[:n], work[n:2*n])
	half := fromF64[T](math.Pi)
	low, high := T(-1), T(1)
	for i := 0; i < 60; i++ {
		mid := (low + high) / 2
		var below T
		esSweep(angles, weights, ring, func(v, l T) {
			if v < mid {
				below += l
			}
		})
		if below < half {
			low = mid
		} else {
			high = mid
		}
	}
	c := (low + high) / 2
	var distance T
	esSweep(angles, weights, ring, func(v, l T) { distance += T(l * esAbs(v-c)) })
	if !isFinite(distance) {
		return 0, &OverflowError{Function: "event_isotropy"}
	}
	return distance, nil
}
