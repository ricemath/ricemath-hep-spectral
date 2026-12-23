function varargout = wiener_deconvolve(data, response, noise_power, signal_power)
%WIENER_DECONVOLVE Call C export rm_hepspectral_wiener_deconvolve.
%   [out] = ricemath.hepspectral.wiener_deconvolve(data, response, noise_power, signal_power)
%
%   Inputs: real scalars; real vectors for the slice arguments (empty where Rust
%   allows an empty slice); triples as one vector x1, y1, z1, x2, ...
%     data: real vector
%     response: real vector
%     noise_power: real vector
%     signal_power: real vector
%   A single input calls the _f32 export and gives single.
%   Output: out. A buffer is a column vector; a result with
%   several parts is a struct. The buffer length follows docs/c-api.md.
%   Errors: ricemath:hepspectral:<kind> with the error detail text. An error in a
%   callback reaches the caller unchanged after the C call. One output more than
%   the listed outputs is err: a C status does not throw, the outputs are [] and
%   err has the fields status, kind_name, message, name and reason.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_hepspectral_call('wiener_deconvolve', data, response, noise_power, signal_power);
end
