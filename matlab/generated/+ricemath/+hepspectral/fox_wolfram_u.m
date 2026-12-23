function varargout = fox_wolfram_u(momenta, std_dev, orders)
%FOX_WOLFRAM_U Call C export rm_hepspectral_fox_wolfram_u.
%   [out, out_std_dev] = ricemath.hepspectral.fox_wolfram_u(momenta, std_dev, orders)
%
%   Inputs: real scalars; real vectors for the slice arguments (empty where Rust
%   allows an empty slice); triples as one vector x1, y1, z1, x2, ...
%     momenta: real vector of 3 numbers for each item
%     std_dev: real vector of 3 numbers for each item
%     orders: count
%   A single input calls the _f32 export and gives single.
%   Output: out, out_std_dev. A buffer is a column vector; a result with
%   several parts is a struct. The buffer length follows docs/c-api.md.
%   Errors: ricemath:hepspectral:<kind> with the error detail text. An error in a
%   callback reaches the caller unchanged after the C call. One output more than
%   the listed outputs is err: a C status does not throw, the outputs are [] and
%   err has the fields status, kind_name, message, name and reason.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_hepspectral_call('fox_wolfram_u', momenta, std_dev, orders);
end
