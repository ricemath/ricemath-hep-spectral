function varargout = jet_image_filter_u(image, std_dev, shape_1, shape_2, kernel, kernel_shape_1, kernel_shape_2)
%JET_IMAGE_FILTER_U Call C export rm_hepspectral_jet_image_filter_u.
%   [out, out_std_dev] = ricemath.hepspectral.jet_image_filter_u(image, std_dev, shape_1, shape_2, kernel, kernel_shape_1, kernel_shape_2)
%
%   Inputs: real scalars; real vectors for the slice arguments (empty where Rust
%   allows an empty slice); triples as one vector x1, y1, z1, x2, ...
%     image: real vector
%     std_dev: real vector
%     shape_1: count
%     shape_2: count
%     kernel: real vector
%     kernel_shape_1: count
%     kernel_shape_2: count
%   A single input calls the _f32 export and gives single.
%   Output: out, out_std_dev. A buffer is a column vector; a result with
%   several parts is a struct. The buffer length follows docs/c-api.md.
%   Errors: ricemath:hepspectral:<kind> with the error detail text. An error in a
%   callback reaches the caller unchanged after the C call. One output more than
%   the listed outputs is err: a C status does not throw, the outputs are [] and
%   err has the fields status, kind_name, message, name and reason.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_hepspectral_call('jet_image_filter_u', image, std_dev, shape_1, shape_2, kernel, kernel_shape_1, kernel_shape_2);
end
