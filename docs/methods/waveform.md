# Methods: waveform

## wiener_deconvolve

What it calculates: a measured waveform with the detector response removed.

Equation: the gain is `conj(H) / (|H|^2 + noise_power / signal_power)`, with `H` the unscaled forward DFT of `response`; the result is the real part of the inverse DFT of the filtered data.

Steps: DFT of `data` and `response` (an FFT for a radix-two length, the direct DFT for other lengths); multiply by the gain; inverse DFT; real part to `out`.

Range and errors: all four inputs have the same length `n > 0`; the powers are in DFT order and even, so the filter is real and circular. The response and spectra are treated as exact. `scratch` has `6 * n` slots.

Source: the spec names no source. The derivation of the gain is not written, so the function stays in the gap list.
