function test_event_shapes()
    % TEST_EVENT_SHAPES Octave tests of thrust, sphericity, linear tensor and event isotropy.
    %   Run with test('matlab/tests/test_event_shapes.m') from the repository root. The
    %   tests read tests/fixtures/event_shapes.tsv in place (HEP_SPECTRAL_EVENT_FIXTURES
    %   can name another file) and compare with 1024 machine epsilons, as the Rust test does.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function rows = fixture_rows()
%!  path = getenv('HEP_SPECTRAL_EVENT_FIXTURES');
%!  if isempty(path)
%!    path = fullfile('tests', 'fixtures', 'event_shapes.tsv');
%!  end
%!  lines = strsplit(fileread(path), "\n");
%!  rows = {};
%!  for k = 1:numel(lines)
%!    if isempty(lines{k}) || lines{k}(1) == '#' || strncmp(lines{k}, 'function', 8)
%!      continue
%!    end
%!    rows{end + 1} = strsplit(lines{k}, "\t", 'CollapseDelimiters', false);
%!  end
%!endfunction

%!function shape_error(call)
%!  caught = false;
%!  try
%!    call();
%!  catch err
%!    caught = strcmp(err.identifier, 'ricemath:hepspectral:invalid');
%!  end
%!  assert(caught);
%!endfunction

%!test
%! % Given the event shape fixtures, each function agrees with the reference values.
%! rows = fixture_rows();
%! assert(numel(rows) > 10);
%! for k = 1:numel(rows)
%!   f = rows{k};
%!   if ~isempty(f{3})
%!     a = strsplit(f{2}, ';');
%!     m = str2double(strsplit(a{1}, ','));
%!     if strcmp(f{1}, 'event_isotropy')
%!       shape_error(@() ricemath.hepspectral.event_isotropy(m, str2double(a{2})));
%!     elseif strcmp(f{1}, 'thrust')
%!       shape_error(@() ricemath.hepspectral.thrust(m));
%!     else
%!       shape_error(@() ricemath.hepspectral.sphericity(m));
%!       shape_error(@() ricemath.hepspectral.linear_tensor(m));
%!     end
%!     continue
%!   end
%!   want = str2double(strsplit(f{4}, ','));
%!   tol = 1024 * eps * str2double(f{5});
%!   if strcmp(f{1}, 'event_isotropy')
%!     a = strsplit(f{2}, ';');
%!     got = ricemath.hepspectral.event_isotropy(str2double(strsplit(a{1}, ',')), str2double(a{2}));
%!   elseif strcmp(f{1}, 'thrust')
%!     t = ricemath.hepspectral.thrust(str2double(strsplit(f{2}, ',')));
%!     got = t([1 5 9])';
%!   else
%!     m = str2double(strsplit(f{2}, ','));
%!     s = ricemath.hepspectral.sphericity(m);
%!     l = ricemath.hepspectral.linear_tensor(m);
%!     got = [s(1:2); l(1:2); s(3:5); l(3:5)]';
%!   end
%!   assert(numel(got), numel(want));
%!   assert(max(abs(got(:)' - want)) <= tol);
%! end

%!test
%! % The uncertainty forms keep the value bits; the work length is two for each particle.
%! m = [1 2 3 -1 0.5 2 0.2 -1 1];
%! s = 0.01 * ones(1, 9);
%! [a, e] = ricemath.hepspectral.thrust_u(m, s);
%! assert(a, ricemath.hepspectral.thrust(m));
%! assert(numel(e), 1);
%! [a, e] = ricemath.hepspectral.sphericity_u(m, s);
%! assert(a, ricemath.hepspectral.sphericity(m));
%! assert(numel(e), 2);
%! [a, e] = ricemath.hepspectral.linear_tensor_u(m, s);
%! assert(a, ricemath.hepspectral.linear_tensor(m));
%! assert(numel(e), 2);
%! assert(ricemath.hepspectral.event_isotropy_work_len(3), 6);

%!error <ring_points> ricemath.hepspectral.event_isotropy([1 2 3], 0)
