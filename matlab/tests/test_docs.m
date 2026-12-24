function test_docs()
    % TEST_DOCS Octave tests: docs/matlab.md equals the example and names every function.
    %   Run with test('matlab/tests/test_docs.m').
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function root = repo_root()
%! % The root of the repository, found from the gateway file.
%! root = fullfile(fileparts(which('ricemath_hepspectral_call')), '..', '..');
%!endfunction

%!function lines = doc_lines(root)
%! % The lines of docs/matlab.md.
%! text = fileread(fullfile(root, 'docs', 'matlab.md'));
%! lines = strsplit(strrep(text, sprintf('\r'), ''), sprintf('\n'));
%!endfunction

%!function block = block_after(lines, first, fence)
%! % The text of the fenced block that opens at the first line at or after first.
%! k = first;
%! while ~strcmp(lines{k}, fence)
%!   k = k + 1;
%! end
%! j = k + 1;
%! while ~strcmp(lines{j}, '```')
%!   j = j + 1;
%! end
%! block = lines(k + 1:j - 1);
%!endfunction

%!function check_lines(got, want, label)
%! % Compare two cell arrays of lines; the error names the first line that differs.
%! for k = 1:max(numel(got), numel(want))
%!   a = '<missing>';
%!   b = '<missing>';
%!   if k <= numel(got)
%!     a = got{k};
%!   end
%!   if k <= numel(want)
%!     b = want{k};
%!   end
%!   if ~strcmp(a, b)
%!     error('%s: line %d differs. got: %s | document: %s', label, k, a, b);
%!   end
%! end
%!endfunction

%!test
%! % the output of the example equals the text block after the marker.
%! root = repo_root();
%! lines = doc_lines(root);
%! marker = find(strcmp(lines, '<!-- expected output of matlab/examples/example.m -->'));
%! assert(numel(marker), 1);
%! want = block_after(lines, marker, '```text');
%! script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
%! got = strsplit(strtrim(evalc(script)), sprintf('\n'));
%! check_lines(got, want, 'example output');

%!test
%! % the matlab block before the marker equals the script.
%! root = repo_root();
%! lines = doc_lines(root);
%! marker = find(strcmp(lines, '<!-- expected output of matlab/examples/example.m -->'));
%! assert(numel(marker), 1);
%! open = find(strcmp(lines(1:marker), '```matlab'), 1, 'last');
%! have = block_after(lines, open, '```matlab');
%! script = strtrim(fileread(fullfile(root, 'matlab', 'examples', 'example.m')));
%! check_lines(have, strsplit(script, sprintf('\n')), 'example script');

%!test
%! % the document has a section for every bound function (a _f32 name has the section of its base).
%! root = repo_root();
%! lines = doc_lines(root);
%! names = ricemath.hepspectral.functions();
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   base = regexprep(names{k}, '_f32$', '');
%!   if isempty(find(strcmp(lines, ['### `' base '`']), 1))
%!     error('docs/matlab.md has no section for %s', names{k});
%!   end
%! end

%!test
%! % a changed output line is reported with its line number.
%! got = {'a = 1', 'b = 2'};
%! want = {'a = 1', 'b = 3'};
%! msg = '';
%! try
%!   check_lines(got, want, 'x');
%! catch e
%!   msg = e.message;
%! end
%! assert(~isempty(strfind(msg, 'line 2 differs')));
