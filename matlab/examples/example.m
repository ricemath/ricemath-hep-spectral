% EXAMPLE Typical calls of the ricemath.hepspectral functions and one error.
%   Run it with the MEX file and matlab/generated on the path.
%
%   Copyright (c) 2026 Kevin J. Rice
pdf = ricemath.hepspectral.langaus_pdf(1.0, 0.5, 0.2, 0.3);
fprintf('langaus_pdf = %.12g\n', pdf);
peak = ricemath.hepspectral.langaus_mode(0.5, 0.2, 0.3);
fprintf('langaus_mode = %.12g\n', peak);
blurred = ricemath.hepspectral.smear([0.1 0.2 0.4 0.3], 0.5, 1.0);
fprintf('smear = %.12g %.12g %.12g %.12g\n', blurred);
fw = ricemath.hepspectral.fox_wolfram([3 0 4 1 2 2 0 0 5 -1 2 1], 3);
fprintf('fox_wolfram = %.12g %.12g %.12g\n', fw);
len = ricemath.hepspectral.compound_poisson_scratch_len(4, 3);
fprintf('compound_poisson_scratch_len = %.12g\n', len);
[value, err] = ricemath.hepspectral.langaus_pdf(1.0, 0.5, -1, 0.3);
fprintf('error: empty = %d, status = %d, kind = %s\n', isempty(value), err.status, err.kind_name);
fprintf('error: message = %s\n', err.message);
