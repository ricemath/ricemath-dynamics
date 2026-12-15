function test_docs()
    % TEST_DOCS Octave tests that keep docs/matlab.md equal to matlab/examples/example.m.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    error('test_docs holds test blocks only; run it through run_tests.m');
end

%!function text = doc_text()
%!  here = fileparts(which('run_tests'));
%!  text = fileread(fullfile(fileparts(fileparts(here)), 'docs', 'matlab.md'));
%!endfunction

%!function block = fenced(text, start, lang)
%!  rest = text(start:end);
%!  tok = regexp(rest, ['```' lang '\n(.*?)```'], 'tokens', 'once');
%!  assert(~isempty(tok), 'no %s block in docs/matlab.md', lang);
%!  block = tok{1};
%!endfunction

%!test
%! here = fileparts(which('run_tests'));
%! root = fileparts(here);
%! text = doc_text();
%! script = fileread(fullfile(root, 'examples', 'example.m'));
%! block = fenced(text, strfind(text, '## Example'), 'matlab');
%! assert(strcmp(block, script), 'matlab block differs from example.m');

%!test
%! here = fileparts(which('run_tests'));
%! root = fileparts(here);
%! text = doc_text();
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! at = strfind(text, marker);
%! assert(numel(at) == 1, 'marker missing or repeated');
%! want = strsplit(fenced(text, at, 'text'), "\n");
%! script = fileread(fullfile(root, 'examples', 'example.m'));
%! got = strsplit(evalc(script), "\n");
%! assert(numel(got), numel(want), 'output line count differs');
%! for k = 1:numel(want)
%!   assert(strcmp(got{k}, want{k}), ...
%!          sprintf('line %d of the output differs from the document', k));
%! end

%!test
%! root = fileparts(fileparts(which('run_tests')));
%! text = doc_text();
%! gen = fullfile(fileparts(root), 'tools', 'matlab', 'gen_mex.py');
%! [status, listing] = system(['python3 -I "' gen '" --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(listing), "\n");
%! assert(numel(names) > 1);
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(text, ['`' strtrim(names{k}) '`'])), 'undocumented: %s', names{k});
%! end
