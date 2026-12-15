function test_docs()
    % TEST_DOCS Check the user page structure and run its documented examples.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    error('test_docs holds test blocks only; run it through run_tests.m');
end

%!function text = doc_text()
%!  here = fileparts(which('run_tests'));
%!  text = fileread(fullfile(fileparts(fileparts(here)), 'docs', 'matlab.md'));
%!endfunction

%!test
%! % Given the user page, when checked, then its sections and footer are complete.
%! text = doc_text();
%! assert(strncmp(text, '# MATLAB and Octave', 19));
%! assert(~isempty(regexp(text, '^# [^\n]+\n\n\*\*Languages:\*\*', 'once')));
%! heads = {'Install', 'Quick start', 'Functions', 'Errors', 'Number types', ...
%!          'Accuracy', 'Release notes', 'Help', 'Technical notes'};
%! last = 0;
%! for k = 1:numel(heads)
%!   at = regexp(text, ['(?m)^## ' heads{k} '$']);
%!   assert(numel(at), 1);
%!   assert(at > last);
%!   last = at;
%! end
%! assert(~isempty(strfind(text, ...
%!   ['[MATLAB and Octave](https://github.com/ricemath/' ...
%!    'ricemath-dynamics/blob/main/docs/matlab.md)'])));
%! assert(~isempty(regexp(text, 'https://justanyone.com.*<!-- user-page -->\s*$', 'once')));
%! banned = {'## Status', '## Why this route', '## Lint and tests', 'PLAN.md', ...
%!           'dev-0', 'mutants', 'fixture', 'route O', 'route X', 'names no overlap'};
%! for k = 1:numel(banned)
%!   assert(isempty(strfind(lower(text), lower(banned{k}))), 'banned: %s', banned{k});
%! end

%!test
%! % Given every public wrapper, when checked, then it has all seven user fields.
%! root = fileparts(fileparts(which('run_tests')));
%! wrappers = dir(fullfile(root, 'generated', '+ricemath', '+dynamics', '*.m'));
%! text = doc_text();
%! fields = {'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'};
%! for k = 1:numel(wrappers)
%!   [~, name] = fileparts(wrappers(k).name);
%!   token = regexp(text, ['(?ms)^### `' name '`\n(.*?)(?=^## |^### |\z)'], 'tokens');
%!   assert(numel(token) == 1, 'missing or repeated section: %s', name);
%!   section = token{1}{1};
%!   for j = 1:numel(fields)
%!     assert(~isempty(strfind(section, ['**' fields{j} ':**'])), ...
%!            'missing %s for %s', fields{j}, name);
%!   end
%!   assert(~isempty(strfind(section, '| Name | Type | Unit | Meaning | Limits |')));
%!   assert(~isempty(regexp(section, ...
%!     '```matlab\n([^`]*?)```\n\s*```text\n([^`]*?)```', 'once')));
%!   assert(~isempty(strfind(section, ['ricemath.dynamics.' name '('])));
%!   assert(~isempty(strfind(text, ['[`' name '`](#' name ')'])));
%! end

%!test
%! % Given numeric input tables, when read, then each row states its accepted class.
%! text = doc_text();
%! text = regexp(text, '(?ms)^## Functions\n(.*?)^## Errors\n', 'tokens');
%! text = text{1}{1};
%! rows = regexp(text, '(?m)^\| `[^`]+` \| ([^|]+) \|', 'tokens');
%! assert(~isempty(rows));
%! for k = 1:numel(rows)
%!   assert(~isempty(regexp(rows{k}{1}, 'double|single|struct', 'once')), ...
%!          'input type omits its numeric class: %s', rows{k}{1});
%! end
%! token = regexp(text, '(?ms)^### `sdof_new`\n(.*?)(?=^### )', 'tokens');
%! assert(~isempty(strfind(token{1}{1}, 'normal')));

%!test
%! % Given each printed example, when run, then its output equals the page exactly.
%! text = doc_text();
%! pairs = regexp(text, '```matlab\n([^`]*?)```\n\s*```text\n([^`]*?)```', 'tokens');
%! wrappers = dir(fullfile(fileparts(fileparts(which('run_tests'))), ...
%!                         'generated', '+ricemath', '+dynamics', '*.m'));
%! assert(numel(pairs) >= numel(wrappers) + 2);
%! for k = 1:numel(pairs)
%!   got = evalc(pairs{k}{1});
%!   assert(strcmp(got, pairs{k}{2}), 'documented output differs in example %d', k);
%! end
