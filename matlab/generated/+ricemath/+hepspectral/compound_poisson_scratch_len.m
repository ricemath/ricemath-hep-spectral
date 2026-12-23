function result = compound_poisson_scratch_len(n, single_len)
%COMPOUND_POISSON_SCRATCH_LEN Call C export rm_hepspectral_compound_poisson_scratch_len for each element.
%   result = ricemath.hepspectral.compound_poisson_scratch_len(n, single_len)
%
%   Inputs: real arrays; scalars broadcast; the input shape is kept.
%     n: element count
%     single_len: element count
%   A single input calls the _f32 export and gives single.
%   Output: an array of the input shape.
%   Errors: ricemath:hepspectral:<kind> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
result = ricemath_hepspectral_call('compound_poisson_scratch_len', n, single_len);
end
