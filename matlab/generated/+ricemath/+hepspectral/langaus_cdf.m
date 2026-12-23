function varargout = langaus_cdf(x, location, width, sigma)
%LANGAUS_CDF Call C export rm_hepspectral_langaus_cdf for each element.
%   result = ricemath.hepspectral.langaus_cdf(x, location, width, sigma)
%   [result, err] = ricemath.hepspectral.langaus_cdf(x, location, width, sigma)
%
%   Inputs: real arrays; scalars broadcast; the input shape is kept.
%     x: coordinate units, see docs/c-api.md
%     location: coordinate units, see docs/c-api.md
%     width: coordinate units, see docs/c-api.md
%     sigma: coordinate units, see docs/c-api.md
%   A single input calls the _f32 export and gives single.
%   Output: an array of the input shape.
%   Errors: ricemath:hepspectral:<kind> with the error detail text. With the
%   second output err, a C status does not throw: result is [] and err has the
%   fields status, kind_name, message, name and reason; err is [] on success.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_hepspectral_call('langaus_cdf', x, location, width, sigma);
end
