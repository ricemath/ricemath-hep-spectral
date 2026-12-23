function test_part1()
    % TEST_PART1 Octave tests of part 1: scalar functions through the MEX gateway.
    %   Run with test('matlab/tests/test_part1.m'). The expected bit patterns come
    %   from one run of the Rust core through the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % langaus module: bits of one Rust run.
%! r = ricemath.hepspectral.langaus_pdf(1.0, 0.5, 0.2, 0.3);
%! want = bitshift(uint64(hex2dec('3FDE5F9D')), 32) + uint64(hex2dec('F15D142A'));
%! assert(typecast(r, 'uint64'), want);

%!test
%! % single input calls the _f32 export and gives single.
%! r = ricemath.hepspectral.langaus_pdf(single(1), single(0.5), single(0.2), single(0.3));
%! assert(class(r), 'single');
%! assert(typecast(r, 'uint32'), uint32(hex2dec('3EF2FCEF')));

%!test
%! % smear and compound_poisson modules: scratch lengths of one Rust run.
%! assert(ricemath.hepspectral.smear_scratch_len(8, 0.5, 1.0), 256);
%! assert(ricemath.hepspectral.compound_poisson_scratch_len(4, 3), 32);

%!test
%! % result struct keeps the C field names.
%! u = ricemath.hepspectral.langaus_pdf_u(1, 0.5, 0.2, 0.3, 0.01, 0.01, 0.01);
%! assert(fieldnames(u), {'first'; 'second'});
%! want = bitshift(uint64(hex2dec('3F854AE4')), 32) + uint64(hex2dec('AE9E6165'));
%! assert(typecast(u.second, 'uint64'), want);

%!test
%! % broadcast keeps the input shape.
%! r = ricemath.hepspectral.langaus_cdf([1 2 3; 4 5 6], 0.5, 0.2, 0.3);
%! assert(size(r), [2 3]);
%! assert(ricemath.hepspectral.langaus_cdf(2, 0.5, 0.2, 0.3), r(1, 2));

%!test
%! % invalid input throws its identifier.
%! id = '';
%! try
%!   ricemath.hepspectral.langaus_pdf(1, 0.5, -1, 0.3);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:hepspectral:invalid');

%!test
%! % a complex input is refused before the gateway.
%! id = '';
%! try
%!   ricemath.hepspectral.langaus_pdf(1i, 0.5, 0.2, 0.3);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:hepspectral:invalid');

%!test
%! % the version equals the version of Cargo.toml.
%! here = fileparts(which('ricemath_hepspectral_call'));
%! text = fileread(fullfile(here, '..', '..', 'Cargo.toml'));
%! tok = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.hepspectral.version(), tok{1});

%!test
%! % every bound name has a wrapper file.
%! here = fileparts(which('ricemath_hepspectral_call'));
%! names = ricemath.hepspectral.functions();
%! for k = 1:numel(names)
%!   if isempty(regexp(names{k}, '_f32$', 'once'))
%!     file = fullfile(here, '..', 'generated', '+ricemath', '+hepspectral', [names{k} '.m']);
%!     assert(exist(file, 'file'), 2);
%!   end
%! end
