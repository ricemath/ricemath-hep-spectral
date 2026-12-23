function varargout = transverse_momentum(f, q, step, terms)
%TRANSVERSE_MOMENTUM Call C export rm_hepspectral_transverse_momentum.
%   [result] = ricemath.hepspectral.transverse_momentum(f, q, step, terms)
%
%   Inputs: real scalars; real vectors for the slice arguments (empty where Rust
%   allows an empty slice); triples as one vector x1, y1, z1, x2, ...
%     f: function handle, called with one real number
%     q: coordinate units, see docs/c-api.md
%     step: grid units
%     terms: count
%   A single input calls the _f32 export and gives single.
%   Output: result. A buffer is a column vector; a result with
%   several parts is a struct. The buffer length follows docs/c-api.md.
%   Errors: ricemath:hepspectral:<kind> with the error detail text. An error in a
%   callback reaches the caller unchanged after the C call. One output more than
%   the listed outputs is err: a C status does not throw, the outputs are [] and
%   err has the fields status, kind_name, message, name and reason.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_hepspectral_call('transverse_momentum', f, q, step, terms);
end
