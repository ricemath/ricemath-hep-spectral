function test_replay()
    % TEST_REPLAY Octave replay of the fixture results file of the Rust core.
    %   Run with test('matlab/tests/test_replay.m'). The file named by
    %   RICEMATH_HEP_SPECTRAL_RESULTS has one R line for each fixture row. Each line
    %   runs through the public wrappers and must give the same status, result bits
    %   (a NaN by its bits) and detail field. A - field is none.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function path = results_path()
%!  path = getenv('RICEMATH_HEP_SPECTRAL_RESULTS');
%!  if isempty(path)
%!    error('replay:unset', ...
%!          'RICEMATH_HEP_SPECTRAL_RESULTS is not set: it names the fixture results file');
%!  end
%!endfunction

%!function x = f64_of(s)
%!  x = typecast(uint32([hex2dec(s(9:16)), hex2dec(s(1:8))]), 'double');
%!endfunction

%!function s = bits_of(x)
%!  u = typecast(double(x), 'uint32');
%!  s = sprintf('%08x%08x', u(2), u(1));
%!endfunction

%!function items = parse_items(field)
%!  % Items of an argument list: floats, integers (i), texts (t), slices (n).
%!  items = {};
%!  if strcmp(field, '-')
%!    return
%!  end
%!  tok = strsplit(field, ',');
%!  k = 1;
%!  while k <= numel(tok)
%!    t = tok{k};
%!    switch t(1)
%!      case 'i'
%!        items{end + 1} = str2double(t(2:end));
%!      case 't'
%!        items{end + 1} = char(sscanf(t(2:end), '%2x')');
%!      case 'n'
%!        n = str2double(t(2:end));
%!        v = zeros(1, n);
%!        for j = 1:n
%!          v(j) = f64_of(tok{k + j});
%!        end
%!        items{end + 1} = v;
%!        k = k + n;
%!      otherwise
%!        items{end + 1} = f64_of(t);
%!    end
%!    k = k + 1;
%!  end
%!endfunction

%!function y = phi_law(name, t)
%!  switch name
%!    case 'normal'
%!      y = complex(exp(-0.5 * t * t), 0);
%!    case 'cauchy'
%!      y = complex(exp(-t), 0);
%!    case 'laplace'
%!      y = complex(1 / (1 + t * t), 0);
%!    otherwise
%!      c = 1 + t * t;
%!      d = c * c * c;
%!      y = complex((1 - 3 * t * t) / d, (3 * t - t * t * t) / d);
%!  end
%!endfunction

%!function got = run_inversion(a)
%!  name = a{1};
%!  tol = 1e-7;
%!  if any(strcmp(name, {'normal', 'cauchy'}))
%!    tol = 1e-10;
%!  end
%!  f = @(t) phi_law(name, t);
%!  [d, e1] = ricemath.hepspectral.density_at(f, a{2}, tol, 1e8, 200000);
%!  [c, e2] = ricemath.hepspectral.distribution_at(f, a{2}, tol, 1e8, 200000);
%!  got = {{[d.value, c.value, d.error, c.error]}, merge_err(e1, e2)};
%!endfunction

%!function e = merge_err(e1, e2)
%!  e = e1;
%!  if isempty(e)
%!    e = e2;
%!  end
%!endfunction

%!function got = run_transverse(a)
%!  if strcmp(a{1}, 'gauss')
%!    f = @(b) exp(-b * b / 2);
%!  else
%!    f = @(b) 1 / ((1 + b * b) * sqrt(1 + b * b));
%!  end
%!  [r, e] = ricemath.hepspectral.transverse_momentum(f, a{2}, 0.001, 4096);
%!  got = {{[r.value, r.error]}, e};
%!endfunction

%!function got = run_beam_tune(a)
%!  j = 0:(a{1} - 1);
%!  turns = cos(2 * pi * (a{3} * j + a{2}));
%!  [r, e] = ricemath.hepspectral.beam_tune(turns);
%!  got = {{r}, e};
%!endfunction

%!function got = run_optimal(a)
%!  [r, w, t, e] = ricemath.hepspectral.optimal_filter(a{1}, a{2}, a{3});
%!  if isempty(e)
%!    got = {{[w(:)', t(:)', r.first, r.second]}, e};
%!  else
%!    got = {{[]}, e};
%!  end
%!endfunction

%!function got = run_langaus(a)
%!  [p, e1] = ricemath.hepspectral.langaus_pdf(a{1}, 0, 1, a{2});
%!  [c, e2] = ricemath.hepspectral.langaus_cdf(a{1}, 0, 1, a{2});
%!  got = {{[p, c]}, merge_err(e1, e2)};
%!endfunction

%!function got = run_row(name, a)
%!  % Run one row through the public wrappers: {values, err}.
%!  switch name
%!    case 'fox_wolfram'
%!      [r, e] = ricemath.hepspectral.fox_wolfram(a{1}, 7);
%!    case 'smear'
%!      [r, e] = ricemath.hepspectral.smear(a{3}, a{1}, a{2});
%!    case 'compound_poisson'
%!      [r, e] = ricemath.hepspectral.compound_poisson(a{1}, a{2}, a{3});
%!    case 'wiener_deconvolve'
%!      [r, e] = ricemath.hepspectral.wiener_deconvolve(a{1}, a{2}, a{3}, a{4});
%!    case 'jet_image_filter'
%!      [r, e] = ricemath.hepspectral.jet_image_filter(a{3}, a{1}, a{2}, a{6}, a{4}, a{5});
%!    case 'langaus'
%!      got = run_langaus(a);
%!      return
%!    case 'characteristic_inversion'
%!      got = run_inversion(a);
%!      return
%!    case 'transverse_momentum'
%!      got = run_transverse(a);
%!      return
%!    case 'beam_tune'
%!      got = run_beam_tune(a);
%!      return
%!    case 'optimal_filter'
%!      got = run_optimal(a);
%!      return
%!    otherwise
%!      error('replay:function', 'no wrapper call for fixture function %s', name);
%!  end
%!  got = {{r(:)'}, e};
%!endfunction

%!function [status, detail, bits] = outcome(got)
%!  % Status, detail field and result bits of one run.
%!  e = got{2};
%!  status = 0;
%!  detail = '-';
%!  if ~isempty(e)
%!    status = e.status;
%!    detail = e.name;
%!  end
%!  bits = {};
%!  v = got{1}{1};
%!  for k = 1:numel(v)
%!    bits{end + 1} = bits_of(v(k));
%!  end
%!endfunction

%!function res = replay(path)
%!  % Replay every R line; res has lines, diffs (cell of text) and the END count.
%!  lines = strsplit(fileread(path), "\n");
%!  res = struct('lines', 0, 'end', -1, 'diffs', {{}}, 'names', {{}});
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if strncmp(lines{k}, 'END', 3)
%!      res.end = str2double(lines{k}(4:end));
%!    elseif strcmp(f{1}, 'R')
%!      res = replay_line(res, f);
%!    end
%!  end
%!endfunction

%!function res = replay_line(res, f)
%!  % Compare one R line: fields are R, type, number, name:case, args, results, status, detail.
%!  parts = strsplit(f{4}, ':');
%!  res.lines = res.lines + 1;
%!  res.names{end + 1} = parts{1};
%!  where = sprintf('line %s, %s', parts{2}, parts{1});
%!  if ~strcmp(f{2}, 'f64')
%!    res.diffs{end + 1} = [where ': type ' f{2} ' is not replayed'];
%!    return
%!  end
%!  [status, detail, bits] = outcome(run_row(parts{1}, parse_items(f{5})));
%!  want = {};
%!  if ~strcmp(f{6}, '-')
%!    want = strsplit(f{6}, ',');
%!  end
%!  if status ~= str2double(f{7})
%!    res.diffs{end + 1} = sprintf('%s: status %d, want %s', where, status, f{7});
%!  elseif ~strcmp(detail, f{8})
%!    res.diffs{end + 1} = sprintf('%s: detail %s, want %s', where, detail, f{8});
%!  elseif status == 0 && ~isequal(bits, want)
%!    got_text = strjoin(bits, ',');
%!    res.diffs{end + 1} = sprintf('%s: result bits differ: %s, want %s', where, got_text, f{6});
%!  end
%!endfunction

%!test
%! % Unset variable: the failure names RICEMATH_HEP_SPECTRAL_RESULTS.
%! old = getenv('RICEMATH_HEP_SPECTRAL_RESULTS');
%! setenv('RICEMATH_HEP_SPECTRAL_RESULTS', '');
%! msg = '';
%! try
%!   results_path();
%! catch e
%!   msg = e.message;
%! end
%! setenv('RICEMATH_HEP_SPECTRAL_RESULTS', old);
%! assert(~isempty(strfind(msg, 'RICEMATH_HEP_SPECTRAL_RESULTS')));

%!test
%! % Every R line gives the same status, bits and detail field as the Rust core.
%! t0 = tic();
%! res = replay(results_path());
%! printf('replayed %d lines of %d (END), %d differences, %.1f s\n', res.lines, res.end, ...
%!        numel(res.diffs), toc(t0));
%! for k = 1:min(10, numel(res.diffs))
%!   printf('DIFF %s\n', res.diffs{k});
%! end
%! assert(res.lines > 0);
%! assert(res.lines, res.end);
%! assert(numel(res.diffs), 0);

%!test
%! % Every bound function either has an R line or is on the list that has none.
%! names = regexp(fileread(results_path()), 'R\t[^\t]*\t[^\t]*\t([a-z_]+):', 'tokens');
%! res.names = cellfun(@(t) t{1}, names, 'UniformOutput', false);
%! covered ={'fox_wolfram', 'smear', 'compound_poisson', 'wiener_deconvolve', ...
%!            'jet_image_filter', 'langaus', 'characteristic_inversion', ...
%!            'transverse_momentum', 'beam_tune', 'optimal_filter'};
%! assert(all(ismember(unique(res.names), covered)));
%! assert(sort(unique(res.names)), sort(covered));
%! % Bound functions that no fixture row runs: the test fails if this list changes.
%! bound = ricemath.hepspectral.functions();
%! bound = bound(cellfun(@isempty, regexp(bound, '_f32$', 'once')));
%! row_wrappers = {'fox_wolfram', 'smear', 'compound_poisson', 'wiener_deconvolve', ...
%!                 'jet_image_filter', 'langaus_pdf', 'langaus_cdf', 'density_at', ...
%!                 'distribution_at', 'transverse_momentum', 'beam_tune', 'optimal_filter'};
%! assert(all(ismember(row_wrappers, bound)));
%! no_line = sort(setdiff(bound, row_wrappers));
%! printf('bound functions without a fixture line: %s\n', strjoin(no_line, ' '));
%! listed = {'apply_filter', 'apply_filter_u', 'beam_tune_u', ...
%!           'compound_poisson_panjer', 'compound_poisson_scratch_len', ...
%!           'compound_poisson_u', 'event_isotropy', 'event_isotropy_work_len', ...
%!           'fox_wolfram_u', 'jet_image_filter_u', 'langaus_cdf_u', 'langaus_mode', ...
%!           'langaus_pdf_u', 'linear_tensor', 'linear_tensor_u', 'smear_kernel', ...
%!           'smear_kernel_scratch_len', 'smear_kernel_u', 'smear_scratch_len', ...
%!           'smear_u', 'sphericity', 'sphericity_u', 'thrust', 'thrust_u', ...
%!           'wiener_deconvolve_u'};
%! assert(no_line(:)', listed);
