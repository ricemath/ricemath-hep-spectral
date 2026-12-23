function result = langaus_pdf(x, location, width, sigma)
%LANGAUS_PDF Call C export rm_hepspectral_langaus_pdf for each element.
%   result = ricemath.hepspectral.langaus_pdf(x, location, width, sigma)
%
%   Inputs: real arrays; scalars broadcast; the input shape is kept.
%     x: coordinate units, see docs/c-api.md
%     location: coordinate units, see docs/c-api.md
%     width: coordinate units, see docs/c-api.md
%     sigma: coordinate units, see docs/c-api.md
%   A single input calls the _f32 export and gives single.
%   Output: an array of the input shape.
%   Errors: ricemath:hepspectral:<kind> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
result = ricemath_hepspectral_call('langaus_pdf', x, location, width, sigma);
end
