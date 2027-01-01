function test_shapes()
    % TEST_SHAPES Octave tests of part 2: slice, buffer and callback functions.
    %   Run with test('matlab/tests/test_shapes.m'). Each expected bit pattern comes
    %   from one run of the Rust function through the C library, with the inputs
    %   that the test names; the tests only compare, they do no arithmetic.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!shared M, D, ONE, TURNS, JK, W1, W2, PHI
%! M = [3 0 4 1 2 2 0 0 5 -1 2 1];
%! D = [0.1 0.2 0.4 0.3];
%! ONE = [0 0.5 0.3 0.2];
%! TURNS = [0.1 0.9 -0.4 0.3 -0.8 0.5 0.2 -0.7 0.6 -0.1 -0.3 0.8 0.4 -0.6 0.7 0];
%! JK = [0 0.125 0 0.125 0.5 0.125 0 0.125 0];
%! W1 = [0.1 0.1 0.1 0.1];
%! W2 = [1 1 1 1];
%! PHI = @(t) exp(-t .^ 2 / 2);

%!function check(got, varargin)
%! % Compare the bits of got (double) with the 16-digit hex words of the Rust run.
%! w = typecast(double(got(:)'), 'uint64');
%! text = '';
%! for k = 1:numel(w)
%!   hi = double(bitshift(w(k), -32));
%!   lo = double(bitand(w(k), uint64(4294967295)));
%!   text = [text sprintf('%08x%08x', hi, lo)];
%! end
%! assert(text, [varargin{:}]);
%!endfunction

%!test
%! % fox_wolfram: bits of one Rust run.
%! r = ricemath.hepspectral.fox_wolfram(M, 3);
%! check(r, '3feffffffffffffe', '3fe6a845a8617b69', '3fd74f2d3f2764ca');

%!test
%! % fox_wolfram_u: out and out_std_dev.
%! [a, b] = ricemath.hepspectral.fox_wolfram_u(M, [0.1 0.1 0.2], 3);
%! check(a, '3feffffffffffffe', '3fe6a845a8617b69', '3fd74f2d3f2764ca');
%! check(b, '3c619597f4663fcc', '3f9354087ea594d5', '3f9a7a9042b4473e');

%!test
%! % smear: column vector of the Rust bits.
%! r = ricemath.hepspectral.smear(D, 0.5, 1.0);
%! assert(size(r), [4 1]);
%! check(r, '3fbf7b515e240856', '3fc504b52d8f4e9c', '3fc70712768147ec', '3fc49944895c3156');

%!test
%! % smear_u: out and out_std_dev.
%! [a, b] = ricemath.hepspectral.smear_u(D, 0.01, 0.5, 1.0);
%! check(a, '3fbf7b515e240856', '3fc504b52d8f4e9c', '3fc70712768147ec', '3fc49944895c3156');
%! check(b, '3f6885b7eb21c312', '3f6bf2fbb563335c', '3f6bf2fbb563335c', '3f6885b7eb21c312');

%!test
%! % smear_kernel: bits of one Rust run.
%! r = ricemath.hepspectral.smear_kernel(D, [0.25 0.5 0.25]);
%! check(r, '3fb999999999999a', '3fccccccccccccce', '3fd4ccccccccccce', '3fd0000000000000');

%!test
%! % smear_kernel_u: out and out_std_dev.
%! [a, b] = ricemath.hepspectral.smear_kernel_u(D, 0.01, [0.25 0.5 0.25]);
%! check(a, '3fb999999999999a', '3fccccccccccccce', '3fd4ccccccccccce', '3fd0000000000000');
%! check(b, '3f76e5b7d16657e1', '3f791530bd7c536f', '3f791530bd7c536f', '3f76e5b7d16657e1');

%!test
%! % compound_poisson: n outputs; the scratch length comes from the C library.
%! r = ricemath.hepspectral.compound_poisson(1.5, ONE, 3);
%! check(r, '3fcc8f879747e7b8', '3fc56ba5a5b0422f', '3fc4e28e45801e16');

%!test
%! % compound_poisson_panjer: bits of one Rust run.
%! r = ricemath.hepspectral.compound_poisson_panjer(1.5, ONE, 3);
%! check(r, '3fcc8f87724b5c1d', '3fc56ba595b88516', '3fc4e28e3ec71b5b');

%!test
%! % compound_poisson_u: out and out_std_dev.
%! [a, b] = ricemath.hepspectral.compound_poisson_u(1.5, ONE, 0.1, 0.01, 3);
%! check(a, '3fcc8f879747e7b8', '3fc56ba5a5b0422f', '3fc4e28e45801e16');
%! check(b, '3f971aa954b67776', '3f7c8f87771c25a0', '3f748211eddb1d2b');

%!test
%! % optimal_filter: the pair of variances and both weight vectors.
%! cov = diag([1 2 1 2 1]);
%! [r, a, t] = ricemath.hepspectral.optimal_filter([0.1 0.5 1 0.6 0.2], ...
%!                                                [0.2 0.6 0 -0.6 -0.2], cov(:)');
%! check([r.first r.second], '3fe7b736e41a0b4c', '400242252b3faff9');
%! check(a, '3fb748d425c5c9ee', '3fcaf31b7791f58f', '3fe7b736e41a0b4c', '3fc939907e40f015',...
%!       '3fc0d10afed5f565');
%! check(t, 'bfddc09d4cb59e78', 'bfe69573b07cdfb4', 'bfb58f492c74c474', '3fe51a00423b3eff',...
%!       '3fdc22ab02f9a956');

%!test
%! % apply_filter: bits of one Rust run.
%! r = ricemath.hepspectral.apply_filter([2 -0.5 1], [1 0 0.5], [0 -1 0.25]);
%! check([r.first r.second], '4004000000000000', '3fe8000000000000');

%!test
%! % apply_filter_u: value and std_dev pairs.
%! r = ricemath.hepspectral.apply_filter_u([2 -0.5 1], [1 0 0.5], [0 -1 0.25], 0.1);
%! check([r.value.first r.value.second r.std_dev.first r.std_dev.second], '4004000000000000',...
%!       '3fe8000000000000', '3fbc9f25c5bfedd9', '3fba634bd77fe1a5');

%!test
%! % beam_tune: bits of one Rust run.
%! r = ricemath.hepspectral.beam_tune(TURNS);
%! check(r, '3fd648d18f01f654');

%!test
%! % beam_tune_u: pair of tune and uncertainty.
%! r = ricemath.hepspectral.beam_tune_u(TURNS, 0.1);
%! check([r.first r.second], '3fd648d18f01f654', '3f6f5470defaf74c');

%!test
%! % jet_image_filter: 2 by 2 image, 3 by 3 kernel.
%! r = ricemath.hepspectral.jet_image_filter([1 2 3 4], 2, 2, JK, 3, 3);
%! check(r, '3ff6000000000000', '3ffc000000000000', '4005000000000000', '4008000000000000');

%!test
%! % jet_image_filter_u: out and out_std_dev.
%! [a, b] = ricemath.hepspectral.jet_image_filter_u([1 2 3 4], 0.1, 2, 2, JK, 3, 3);
%! check(a, '3ff6000000000000', '3ffc000000000000', '4005000000000000', '4008000000000000');
%! check(b, '3fabe59eba3a165c', '3fabe59eba3a165c', '3fabe59eba3a165c', '3fabe59eba3a165c');

%!test
%! % wiener_deconvolve: scratch of 6*n from the length rule.
%! r = ricemath.hepspectral.wiener_deconvolve([1 2 3 4], [1 0.5 0 0], W1, W2);
%! check(r, 'bfcd653dd123e144', '3fff08d8f33baf30', '3fffe1912969bcbc', '40057175f4e03668');

%!test
%! % wiener_deconvolve_u: out and out_std_dev.
%! [a, b] = ricemath.hepspectral.wiener_deconvolve_u([1 2 3 4], [1 0.5 0 0], W1, W2, 0.1);
%! check(a, 'bfcd653dd123e144', '3fff08d8f33baf30', '3fffe1912969bcbc', '40057175f4e03668');
%! check(b, '3fb9046ea075c33b', '3fb9046ea075c33b', '3fb9046ea075c33b', '3fb9046ea075c33b');

%!test
%! % density_at: callback through the guarded handle.
%! r = ricemath.hepspectral.density_at(PHI, 0.5, 1e-8, 10, 100);
%! check([r.value r.error], '3fd6883d024d54de', '3e065da06a9efed1');

%!test
%! % distribution_at: callback through the guarded handle.
%! r = ricemath.hepspectral.distribution_at(PHI, 0.5, 1e-8, 10, 100);
%! check([r.value r.error], '3fe62075e232e07a', '3ddb464e240cd158');

%!test
%! % transverse_momentum: real integrand.
%! r = ricemath.hepspectral.transverse_momentum(@(r) exp(-r), 1, 0.1, 50);
%! check([r.value r.error], '3fd6a09e5cae4531', '3f3b22815f0d41c9');

%!function id = error_id(varargin)
%! % Run one wrapper call that must fail; return the identifier of its error.
%! id = '';
%! try
%!   feval(varargin{:});
%! catch err
%!   id = err.identifier;
%! end
%!endfunction

%!test
%! % one bad length throws its identifier (a slice that the library refuses).
%! assert(error_id(@ricemath.hepspectral.apply_filter, [1 2], 1, [1 2]), ...
%!        'ricemath:hepspectral:length');
%! assert(error_id(@ricemath.hepspectral.smear, D, 0.5, -1), 'ricemath:hepspectral:invalid');

%!test
%! % an empty vector reaches the library, which answers with its own status.
%! assert(error_id(@ricemath.hepspectral.apply_filter, [], [], []), 'ricemath:hepspectral:length');
%! assert(error_id(@ricemath.hepspectral.beam_tune, zeros(1, 0)), 'ricemath:hepspectral:invalid');

%!test
%! % a triples vector must hold 3 numbers for each item.
%! assert(error_id(@ricemath.hepspectral.fox_wolfram, [1 0 0 0], 3), 'ricemath:hepspectral:length');

%!test
%! % a count must be a non-negative integer; a scalar argument has one element.
%! assert(error_id(@ricemath.hepspectral.fox_wolfram, M, 2.5), 'ricemath:hepspectral:invalid');
%! assert(error_id(@ricemath.hepspectral.fox_wolfram, M, [1 2]), 'ricemath:hepspectral:invalid');

%!test
%! % a library status passes its identifier: too few orders fits, zero is an error.
%! assert(error_id(@ricemath.hepspectral.fox_wolfram, M, 0), 'ricemath:hepspectral:length');

%!test
%! % too many outputs, a complex slice and a callback that is no handle.
%! assert(error_id(@(x) nthargout(1:3, @ricemath.hepspectral.apply_filter, x, x, x), 1), ...
%!        'ricemath:hepspectral:invalid');
%! assert(error_id(@ricemath.hepspectral.apply_filter, [1i 2], [1 2], [1 2]), ...
%!        'ricemath:hepspectral:invalid');
%! assert(error_id(@ricemath.hepspectral.density_at, 3, 0.5, 1e-8, 10, 100), ...
%!        'ricemath:hepspectral:invalid');

%!test
%! % single input calls the _f32 export and gives single.
%! r = ricemath.hepspectral.apply_filter(single([2 -0.5 1]), [1 0 0.5], [0 -1 0.25]);
%! assert(class(r.first), 'single');
%! assert(typecast(r.first, 'uint32'), uint32(hex2dec('40200000')));
%! s = ricemath.hepspectral.smear(single(D), 0.5, 1.0);
%! assert(class(s), 'single');
%! assert(size(s), [4 1]);

%!test
%! % an error in a user function reaches the caller with its own identifier and message.
%! fail = @(x) error('user:thrown', 'callback failed at %g', x);
%! for name = {'density_at', 'distribution_at'}
%!   try
%!     feval(['ricemath.hepspectral.' name{1}], fail, 0.5, 1e-8, 10, 100);
%!     err = [];
%!   catch err
%!   end
%!   assert(err.identifier, 'user:thrown');
%!   assert(err.message(1:18), 'callback failed at');
%! end
%! assert(error_id(@ricemath.hepspectral.transverse_momentum, fail, 1, 0.1, 50), 'user:thrown');

%!function y = counted(x)
%! % A user function that counts its calls in the root appdata and always fails.
%! setappdata(0, 'rm_calls', getappdata(0, 'rm_calls') + 1);
%! y = x;
%! error('user:once', 'stop');
%!endfunction

%!test
%! % the user function is not called again after its first error.
%! setappdata(0, 'rm_calls', 0);
%! assert(error_id(@ricemath.hepspectral.transverse_momentum, @counted, 1, 0.1, 50), 'user:once');
%! assert(getappdata(0, 'rm_calls'), 1);
%! rmappdata(0, 'rm_calls');

%!test
%! % a callback result that is not a real scalar is a callback error.
%! bad = {@(x) [1 2], @(x) 'a', @(x) {}, @(x) zeros(0, 1)};
%! for k = 1:numel(bad)
%!   assert(error_id(@ricemath.hepspectral.transverse_momentum, bad{k}, 1, 0.1, 50), ...
%!          'ricemath:hepspectral:callback');
%! end
%! assert(error_id(@ricemath.hepspectral.transverse_momentum, @(x) 1i * x, 1, 0.1, 50), ...
%!        'ricemath:hepspectral:callback');
%! assert(error_id(@ricemath.hepspectral.density_at, @(x) [1 2 3], 0.5, 1e-8, 10, 100), ...
%!        'ricemath:hepspectral:callback');

%!test
%! % a characteristic function may return a complex number.
%! r = ricemath.hepspectral.density_at(@(t) complex(exp(-t .^ 2 / 2), 0), 0.5, 1e-8, 10, 100);
%! s = ricemath.hepspectral.density_at(PHI, 0.5, 1e-8, 10, 100);
%! assert(typecast([r.value r.error], 'uint64'), typecast([s.value s.error], 'uint64'));

%!test
%! % Number forms and batch calls assigned to a later MATLAB task are skipped.
%! here = fileparts(which('ricemath_hepspectral_call'));
%! script = fullfile(here, '..', '..', 'tools', 'matlab', 'gen_mex.py');
%! [status, text] = system(['python3 -I "' script '" --list-skipped']);
%! assert(status, 0);
%! deferred = {'langaus_pdf_ratio', 'langaus_pdf_i64', ...
%!             'langaus_cdf_ratio', 'langaus_cdf_i64', ...
%!             'smear_scratch_len_ratio', 'smear_scratch_len_i64', ...
%!             'langaus_pdf_batch', 'langaus_cdf_batch'};
%! % The other languages get the batch calls with a later task.
%! % docs/language-coverage.md gives the reason for these missing forms.
%! skipped = strsplit(strtrim(text));
%! assert(sort(skipped(:)), sort(deferred(:)));

%!test
%! % each of the 21 functions has a wrapper and a gateway entry.
%! here = fileparts(which('ricemath_hepspectral_call'));
%! want = {'fox_wolfram', 'compound_poisson', 'compound_poisson_panjer', 'compound_poisson_u', ...
%!         'optimal_filter', 'apply_filter', 'apply_filter_u', 'jet_image_filter', ...
%!         'jet_image_filter_u', 'fox_wolfram_u', 'smear', 'smear_kernel', 'smear_u', ...
%!         'smear_kernel_u', 'beam_tune', 'beam_tune_u', 'wiener_deconvolve', ...
%!         'wiener_deconvolve_u', 'density_at', 'distribution_at', 'transverse_momentum'};
%! names = ricemath.hepspectral.functions();
%! for k = 1:numel(want)
%!   assert(any(strcmp(names, want{k})), true);
%!   assert(any(strcmp(names, [want{k} '_f32'])), true);
%!   file = fullfile(here, '..', 'generated', '+ricemath', '+hepspectral', [want{k} '.m']);
%!   assert(exist(file, 'file'), 2);
%! end
