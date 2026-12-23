function result = smear_kernel_scratch_len(n, kernel_len)
%SMEAR_KERNEL_SCRATCH_LEN Call C export rm_hepspectral_smear_kernel_scratch_len for each element.
%   result = ricemath.hepspectral.smear_kernel_scratch_len(n, kernel_len)
%
%   Inputs: real arrays; scalars broadcast; the input shape is kept.
%     n: element count
%     kernel_len: element count
%   A single input calls the _f32 export and gives single.
%   Output: an array of the input shape.
%   Errors: ricemath:hepspectral:<kind> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
result = ricemath_hepspectral_call('smear_kernel_scratch_len', n, kernel_len);
end
