function varargout = apply_filter_u(samples, amplitude_weights, time_weights, std_dev)
%APPLY_FILTER_U Call C export rm_hepspectral_apply_filter_u.
%   [result] = ricemath.hepspectral.apply_filter_u(samples, amplitude_weights, time_weights, std_dev)
%
%   Inputs: real scalars; real vectors for the slice arguments (empty where Rust
%   allows an empty slice); triples as one vector x1, y1, z1, x2, ...
%     samples: real vector
%     amplitude_weights: real vector
%     time_weights: real vector
%     std_dev: real vector
%   A single input calls the _f32 export and gives single.
%   Output: result. A buffer is a column vector; a result with
%   several parts is a struct. The buffer length follows docs/c-api.md.
%   Errors: ricemath:hepspectral:<kind> with the error detail text. An error in a
%   callback reaches the caller unchanged after the C call. One output more than
%   the listed outputs is err: a C status does not throw, the outputs are [] and
%   err has the fields status, kind_name, message, name and reason.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_hepspectral_call('apply_filter_u', samples, amplitude_weights, time_weights, std_dev);
end
