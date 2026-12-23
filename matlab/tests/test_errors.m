function test_errors()
    % TEST_ERRORS Octave tests of the two error forms: throw, or [result, err].
    %   Run with test('matlab/tests/test_errors.m'). The fixtures hold no
    %   error row, so each kind below comes from a call that the C library refuses.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % invalid, one-output form: throws ricemath:hepspectral:invalid with the detail text.
%! id = '';
%! msg = '';
%! try
%!   ricemath.hepspectral.langaus_pdf(1, 0.5, -1, 0.3);
%! catch e
%!   id = e.identifier;
%!   msg = e.message;
%! end
%! assert(id, 'ricemath:hepspectral:invalid');
%! assert(~isempty(strfind(msg, ': ')));

%!test
%! % invalid, two-output form: no throw; result is [] and err has the detail fields.
%! [r, err] = ricemath.hepspectral.langaus_pdf(1, 0.5, -1, 0.3);
%! assert(r, []);
%! assert(fieldnames(err), {'status'; 'kind_name'; 'message'; 'name'; 'reason'});
%! assert(err.status, 1);
%! assert(err.kind_name, 'invalid');
%! assert(~isempty(err.name));
%! assert(~isempty(err.reason));
%! assert(err.message, [err.name ': ' err.reason]);

%!test
%! % success, two-output form: err is [].
%! [r, err] = ricemath.hepspectral.langaus_pdf(1, 0.5, 0.2, 0.3);
%! assert(err, []);
%! assert(r, ricemath.hepspectral.langaus_pdf(1, 0.5, 0.2, 0.3));

%!test
%! % length, one-output form: throws ricemath:hepspectral:length.
%! id = '';
%! try
%!   ricemath.hepspectral.apply_filter([1 2], 1, [1 2]);
%! catch e
%!   id = e.identifier;
%! end
%! assert(id, 'ricemath:hepspectral:length');

%!test
%! % length, two-output form: three outputs hold the values, err is the last.
%! [r, err] = ricemath.hepspectral.apply_filter([1 2], 1, [1 2]);
%! assert(r, []);
%! assert(err.status, 2);
%! assert(err.kind_name, 'length');
%! assert(err.name, 'amplitude_weights');
%! assert(err.reason, 'incorrect length');

%!test
%! % a function with several value outputs: err follows the last value output.
%! [r, a, t, err] = ricemath.hepspectral.optimal_filter([1 2], [1 2 3], [1 0 0 1]);
%! assert([r, a, t], [[], [], []]);
%! assert(err.kind_name, 'length');
%! cov = [1 0 0 0 2 0 0 0 1];
%! [r, a, t, err] = ricemath.hepspectral.optimal_filter([0.1 0.5 1], [0.2 0.6 0], cov);
%! assert(err, []);
%! assert(isstruct(r));

%!test
%! % the single form picks the _f32 export and gives the same error forms.
%! [r, err] = ricemath.hepspectral.langaus_pdf(single(1), single(0.5), single(-1), single(0.3));
%! assert(r, []);
%! assert(err.kind_name, 'invalid');

%!test
%! % a slice function in the two-output form: the invalid kind, no throw.
%! [r, err] = ricemath.hepspectral.smear([0.1 0.2 0.4 0.3], 0.5, -1);
%! assert(r, []);
%! assert(err.status, 1);
%! assert(err.name, 'resolution');

%!test
%! % a callback error is not a C status: it throws even in the two-output form.
%! id = '';
%! try
%!   [r, err] = ricemath.hepspectral.density_at(@(t) error('my:id', 'boom'), 0.5, 1e-8, 10, 100);
%! catch e
%!   id = e.identifier;
%! end
%! assert(id, 'my:id');

%!test
%! % a bad argument type is refused before the C library, in both forms.
%! id = '';
%! try
%!   [r, err] = ricemath.hepspectral.langaus_pdf(1i, 0.5, 0.2, 0.3);
%! catch e
%!   id = e.identifier;
%! end
%! assert(id, 'ricemath:hepspectral:invalid');
