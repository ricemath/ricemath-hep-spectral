function varargout = optimal_filter(pulse, slope, covariance)
%OPTIMAL_FILTER Call C export rm_hepspectral_optimal_filter.
%   [result, amplitude_weights, time_weights] = ricemath.hepspectral.optimal_filter(pulse, slope, covariance)
%
%   Inputs: real scalars; real vectors for the slice arguments (empty where Rust
%   allows an empty slice); triples as one vector x1, y1, z1, x2, ...
%     pulse: real vector
%     slope: real vector
%     covariance: real vector
%   A single input calls the _f32 export and gives single.
%   Output: result, amplitude_weights, time_weights. A buffer is a column vector; a result with
%   several parts is a struct. The buffer length follows docs/c-api.md.
%   Errors: ricemath:hepspectral:<kind> with the error detail text. An error in a
%   callback reaches the caller unchanged after the C call. One output more than
%   the listed outputs is err: a C status does not throw, the outputs are [] and
%   err has the fields status, kind_name, message, name and reason.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_hepspectral_call('optimal_filter', pulse, slope, covariance);
end
