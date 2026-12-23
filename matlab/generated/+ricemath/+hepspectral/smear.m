function varargout = smear(density, step, resolution)
%SMEAR Call C export rm_hepspectral_smear.
%   [out] = ricemath.hepspectral.smear(density, step, resolution)
%
%   Inputs: real scalars; real vectors for the slice arguments (empty where Rust
%   allows an empty slice); triples as one vector x1, y1, z1, x2, ...
%     density: real vector
%     step: grid units
%     resolution: grid units
%   A single input calls the _f32 export and gives single.
%   Output: out. A buffer is a column vector; a result with
%   several parts is a struct. The buffer length follows docs/c-api.md.
%   Errors: ricemath:hepspectral:<kind> with the error detail text. An error in a
%   callback reaches the caller unchanged after the C call. One output more than
%   the listed outputs is err: a C status does not throw, the outputs are [] and
%   err has the fields status, kind_name, message, name and reason.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_hepspectral_call('smear', density, step, resolution);
end
