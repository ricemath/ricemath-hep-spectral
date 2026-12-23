function result = langaus_cdf_u(x, location, width, sigma, std_dev_location, std_dev_width, std_dev_sigma)
%LANGAUS_CDF_U Call C export rm_hepspectral_langaus_cdf_u for each element.
%   result = ricemath.hepspectral.langaus_cdf_u(x, location, width, sigma, std_dev_location, std_dev_width, std_dev_sigma)
%
%   Inputs: real arrays; scalars broadcast; the input shape is kept.
%     x: coordinate units, see docs/c-api.md
%     location: coordinate units, see docs/c-api.md
%     width: coordinate units, see docs/c-api.md
%     sigma: coordinate units, see docs/c-api.md
%     std_dev_location: coordinate units, see docs/c-api.md
%     std_dev_width: coordinate units, see docs/c-api.md
%     std_dev_sigma: coordinate units, see docs/c-api.md
%   A single input calls the _f32 export and gives single.
%   Output: a struct with fields first and second.
%   Errors: ricemath:hepspectral:<kind> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
result = ricemath_hepspectral_call('langaus_cdf_u', x, location, width, sigma, std_dev_location, std_dev_width, std_dev_sigma);
end
