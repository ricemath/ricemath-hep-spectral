function result = smear_scratch_len(n, step, resolution)
%SMEAR_SCRATCH_LEN Call C export rm_hepspectral_smear_scratch_len for each element.
%   result = ricemath.hepspectral.smear_scratch_len(n, step, resolution)
%
%   Inputs: real arrays; scalars broadcast; the input shape is kept.
%     n: element count
%     step: grid units
%     resolution: grid units
%   A single input calls the _f32 export and gives single.
%   Output: an array of the input shape.
%   Errors: ricemath:hepspectral:<kind> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
result = ricemath_hepspectral_call('smear_scratch_len', n, step, resolution);
end
