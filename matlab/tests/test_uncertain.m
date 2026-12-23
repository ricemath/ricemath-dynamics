function test_uncertain()
    % TEST_UNCERTAIN Numbers with an uncertainty agree with tests/data/uncertain_reference.tsv.
    %   Copyright (c) 2026 Kevin J. Rice
    error('run through run_tests.m');
end

%!function [name, index, x, grad] = parse_row(line)
%!  f = strsplit(line, "\t");
%!  name = f{1};
%!  index = str2double(f{2}) + 1;
%!  x = str2double(strsplit(f{3}, ','));
%!  grad = str2double(strsplit(f{5}, ','));
%!endfunction

%!function out = pick(r, name, index)
%!  if isstruct(r) && isfield(r, 'value')
%!    out = r;
%!  else
%!    keys = fieldnames(r);
%!    out = r.(keys{index});
%!  end
%!endfunction

%!test
%! % Given the reference file, when records with std_dev 0 are used, then value bits and gradient agree.
%! here = fileparts(mfilename('fullpath'));
%! text = fileread(fullfile(here, '..', '..', 'tests', 'data', 'uncertain_reference.tsv'));
%! lines = strsplit(text, "\n");
%! rows = 0;
%! for k = 1:numel(lines)
%!   if isempty(lines{k}) || lines{k}(1) == '#'
%!     continue
%!   end
%!   [name, index, x, grad] = parse_row(lines{k});
%!   if strncmp(name, 'sdof_', 5)
%!     continue
%!   end
%!   args = num2cell(x);
%!   if strncmp(name, 'zeta_from_decay_', 16)
%!     args{end + 1} = str2double(name(17:end));
%!     name = 'zeta_from_decay';
%!   end
%!   fun = str2func(['ricemath.dynamics.' name]);
%!   plain = fun(args{:});
%!   rec = args;
%!   for j = 1:numel(x)
%!     rec{j} = struct('value', x(j), 'std_dev', 0);
%!   end
%!   r = fun(rec{:});
%!   if isfield(r, 'value')
%!     out = r;
%!     want = plain;
%!   else
%!     keys = setdiff(fieldnames(r), {'unavailable'}, 'stable');
%!     out = r.(keys{index});
%!     want = plain(index);
%!   end
%!   assert(out.value, want);
%!   assert(out.std_dev, 0);
%!   assert(out.gradient, grad, 1e-9 * max(abs(grad)) + 1e-12);
%!   rows = rows + 1;
%! end
%! assert(rows > 15);

%!test
%! % Given a bad std_dev, when the function runs, then the error names std_dev.
%! for bad = [-1 Inf NaN]
%!   try
%!     ricemath.dynamics.resonance_peak(struct('value', 0.05, 'std_dev', bad));
%!     assert(false);
%!   catch err
%!     assert(~isempty(strfind(err.message, 'std_dev')));
%!   end
%! end

%!test
%! % Given an input near its limit, when the function runs, then the result has the near_limit warning.
%! lastwarn('');
%! r = ricemath.dynamics.resonance_peak(struct('value', 0.05, 'std_dev', 0.03));
%! [~, id] = lastwarn();
%! assert(id, 'ricemath:dynamics:near_limit');
%! assert(isfinite(r.ratio.value));

%!test
%! % Given an array of structs, when the function runs, then an error is given.
%! try
%!   ricemath.dynamics.resonance_peak(repmat(struct('value', 0.05, 'std_dev', 0), 1, 2));
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:dynamics:invalid_argument');
%! end

%!test
%! % Given plain numbers, when the function runs, then the result is a plain double array.
%! r = ricemath.dynamics.resonance_peak(0.05);
%! assert(isa(r, 'double') && ~isstruct(r));
