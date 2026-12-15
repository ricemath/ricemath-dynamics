function test_replay()
    % TEST_REPLAY Octave replay of every fixture row through the public wrappers.
    %   Reads the file named by RICEMATH_DYNAMICS_RESULTS (made by the native producer
    %   wasm/examples/fixture_results.rs). Run through run_tests.m.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    error('test_replay holds test blocks only; run it through run_tests.m');
end

%!function names = function_names()
%!  names = {'free_response', 'central_difference', 'rayleigh_coefficients', 'rayleigh_ratio', ...
%!           'zeta_from_decay', 'zeta_from_half_power', 'rayleigh_damping_matrix', ...
%!           'modal_damping_matrix', 'modal_damping_ratios', 'harmonic_response', ...
%!           'resonance_peak', 'modes_work_len', 'modes', 'newmark', 'newmark_bilinear', ...
%!           'newmark_mdof_work_len', 'newmark_mdof', 'piecewise_exact', 'piecewise_peak', ...
%!           'energy_history', 'input_energy_spectrum', 'participation', 'srss', ...
%!           'cqc_correlation', 'cqc', 'modal_time_history', 'modal_force_frf', ...
%!           'modal_ground_frf', 'step_response', 'rectangular_pulse_response', ...
%!           'ramp_step_response', 'half_sine_pulse_response', 'triangular_pulse_response', ...
%!           'response_spectrum', 'response_spectrum_total', 'ductility_demand', ...
%!           'yield_strength_for_ductility', 'constant_ductility_spectrum'};
%!endfunction

%!function names = unbound_names()
%!  % Functions of the native protocol without an export in the MEX gateway.
%!  names = {'modes_work_len', 'newmark_mdof_work_len'};
%!endfunction

%!function names = no_row_names()
%!  % Bound functions that the native producer cannot express (it skips constructors).
%!  names = {'sdof_new', 'sdof_from_period', 'sdof_from_mass_stiffness', 'sdof_period', ...
%!           'sdof_damped_omega'};
%!endfunction

%!function layouts = layout_table()
%!  % Per function number: protocol layout and wrapper argument order. "name=size" takes
%!  % size values (a count name, nn for n*n, * for the rest); a bare n, k or np is a count.
%!  layouts = {
%!    'sys=2 u0 v0 t', 'sys u0 v0 t';
%!    'sys=2 dt init=2 p=*', 'sys dt p init';
%!    'oi oj zi zj', 'oi oj zi zj';
%!    'a0 a1 w', 'a0 a1 w';
%!    'uf ul cy', 'uf ul cy';
%!    'f1 f2', 'f1 f2';
%!    'a0 a1 n m=nn k=nn', 'a0 a1 m k n';
%!    'n m=nn phi=nn w2=n z=n', 'm phi w2 z n';
%!    'n c=nn phi=nn w2=n', 'c phi w2 n';
%!    'zeta r', 'zeta r';
%!    'zeta', 'zeta';
%!    'n', '';
%!    'n k=nn m=nn', 'k m n';
%!    'sys=2 g b dt init=2 p=*', 'sys g b dt p init';
%!    'sys=2 fy h dt p=*', 'sys fy h dt p';
%!    'n', '';
%!    'n dt m=nn c=nn k=nn u0=n v0=n p=*', 'm c k n dt p u0 v0';
%!    'sys=2 dt init=2 p=*', 'sys dt p init';
%!    'sys=2 dt p=*', 'sys dt p';
%!    'sys=2 dt ag=*', 'sys dt ag';
%!    'dt zeta np periods=np ag=*', 'ag dt zeta periods';
%!    'n m=nn phi=n iota=n', 'm n phi iota';
%!    'r=*', 'r';
%!    'beta zeta', 'beta zeta';
%!    'zeta k r=k omega=k', 'r omega zeta';
%!    'zeta dt n dof w2=n phi=nn gamma=n ag=*', 'w2 phi gamma zeta ag dt dof';
%!    'zeta w n w2=n phi=nn force=n', 'w2 phi zeta force w';
%!    'zeta w n w2=n phi=nn gamma=n', 'w2 phi gamma zeta w';
%!    'sys=2 t', 'sys t';
%!    'sys=2 td t', 'sys td t';
%!    'sys=2 tr t', 'sys tr t';
%!    'sys=2 td t', 'sys td t';
%!    'sys=2 td t', 'sys td t';
%!    'dt zeta np periods=np ag=*', 'ag dt zeta periods';
%!    'dt zeta np periods=np ag=*', 'ag dt zeta periods';
%!    'sys=2 fy h dt ag=*', 'sys fy h dt ag';
%!    'sys=2 mu h dt ag=*', 'sys mu h dt ag';
%!    'dt zeta mu h np periods=np ag=*', 'ag dt zeta mu h periods'};
%!endfunction

%!function path = results_path()
%!  path = getenv('RICEMATH_DYNAMICS_RESULTS');
%!  if isempty(path)
%!    error('RICEMATH_DYNAMICS_RESULTS is not set: it names the fixture results file');
%!  end
%!  if exist(path, 'file') ~= 2
%!    error('RICEMATH_DYNAMICS_RESULTS names a missing file: %s', path);
%!  end
%!endfunction

%!function x = from_hex(text, cls)
%!  % A comma list of 16 digit hex words, or - for none, as uint64 bit patterns or doubles.
%!  if strcmp(text, '-')
%!    x = zeros(1, 0, 'uint64');
%!  else
%!    words = reshape(strrep(text, ',', ''), 16, [])';
%!    x = typecast(hex2num(words)', 'uint64');
%!  end
%!  if strcmp(cls, 'double')
%!    x = typecast(x, 'double');
%!  end
%!endfunction

%!function [values, ok] = split_layout(layout, data)
%!  % Cuts the protocol values by the layout. ok is false when the values do not fit.
%!  values = struct();
%!  counts = struct('n', 0, 'k', 0, 'np', 0);
%!  pos = 1;
%!  ok = true;
%!  persistent tokens = struct();
%!  key = strrep(strrep(strrep(layout, ' ', '_'), '=', '_'), '*', 'rest');
%!  if ~isfield(tokens, key)
%!    tokens.(key) = cellfun(@(x) strsplit(x, '='), strsplit(layout, ' '), ...
%!                          'UniformOutput', false);
%!  end
%!  items = tokens.(key);
%!  for i = 1:numel(items)
%!    parts = items{i};
%!    size_text = '1';
%!    if numel(parts) == 2
%!      size_text = parts{2};
%!    end
%!    if strcmp(size_text, '*')
%!      len = numel(data) - pos + 1;
%!    elseif strcmp(size_text, 'nn')
%!      len = counts.n ^ 2;
%!    elseif isfield(counts, size_text)
%!      len = counts.(size_text);
%!    else
%!      len = str2double(size_text);
%!    end
%!    if len < 0 || pos + len - 1 > numel(data)
%!      ok = false;
%!      return;
%!    end
%!    values.(parts{1}) = data(pos:pos + len - 1);
%!    if isfield(counts, parts{1}) && numel(parts) == 1
%!      counts.(parts{1}) = data(pos);
%!    end
%!    pos = pos + len;
%!  end
%!  % The native protocol carries unused matrix entries for the n=0 error row.
%!  % Its dispatcher calls the core with empty slices and returns before checking rest.
%!  unused_matrix = strcmp(layout, 'a0 a1 n m=nn k=nn') && counts.n == 0;
%!  ok = (pos == numel(data) + 1) || unused_matrix;
%!endfunction

%!function args = wrapper_args(values, order)
%!  args = {};
%!  persistent orders = struct();
%!  key = strrep(order, ' ', '_');
%!  if ~isfield(orders, key)
%!    orders.(key) = strsplit(order, ' ');
%!  end
%!  names = orders.(key);
%!  for i = 1:numel(names)
%!    if strcmp(names{i}, 'sys')
%!      args{end + 1} = struct('omega', values.sys(1), 'zeta', values.sys(2));
%!    else
%!      args{end + 1} = values.(names{i});
%!    end
%!  end
%!endfunction

%!function args = convert_args(args, precision)
%!  if strcmp(precision, 'f32')
%!    for i = 1:numel(args)
%!      if isstruct(args{i})
%!        args{i} = structfun(@single, args{i}, 'UniformOutput', false);
%!      else
%!        args{i} = single(args{i});
%!      end
%!    end
%!  end
%!endfunction

%!function bits = bits_of(x)
%!  x = double(x);
%!  bits = typecast(x(:)', 'uint64');
%!endfunction

%!function why = compare_row(fields)
%!  % Runs one result line through the wrapper; gives '' when everything agrees.
%!  why = '';
%!  f = str2double(fields{3}) + 1;
%!  layouts = layout_table();
%!  data = from_hex(fields{5}, 'double');
%!  [values, ok] = split_layout(layouts{f, 1}, data);
%!  if ~ok
%!    why = 'the argument values do not fit the layout';
%!    return;
%!  end
%!  args = convert_args(wrapper_args(values, layouts{f, 2}), fields{2});
%!  name = function_names(){f};
%!  [out, err] = feval(['ricemath.dynamics.' name], args{:});
%!  status = str2double(fields{7});
%!  if status ~= 0
%!    why = compare_error(out, err, status, fields{8});
%!  elseif ~isempty(err)
%!    why = 'unexpected error';
%!  elseif ~isequal(bits_of(out), from_hex(fields{6}, 'uint64'))
%!    why = 'result bits differ';
%!  end
%!endfunction

%!function why = compare_error(out, err, status, field)
%!  why = '';
%!  if ~isempty(out)
%!    why = 'result is not empty on error';
%!  elseif ~isstruct(err) || err.status ~= status
%!    why = 'status differs';
%!  elseif ~strcmp(detail_field(err), field)
%!    why = ['detail field differs: ' detail_field(err) ' / ' field];
%!  end
%!endfunction

%!function field = detail_field(err)
%!  field = '-';
%!  if isfield(err, 'field') && ~isempty(err.field)
%!    field = err.field;
%!  end
%!endfunction

%!test
%! saved = getenv('RICEMATH_DYNAMICS_RESULTS');
%! unsetenv('RICEMATH_DYNAMICS_RESULTS');
%! message = '';
%! try
%!   results_path();
%! catch caught
%!   message = caught.message;
%! end
%! setenv('RICEMATH_DYNAMICS_RESULTS', saved);
%! assert(~isempty(strfind(message, 'RICEMATH_DYNAMICS_RESULTS')));

%!test
%! assert(isempty(from_hex('-', 'uint64')));
%! assert(from_hex('3ff0000000000000,7ff8000000000000', 'uint64'), ...
%!        uint64([4607182418800017408, 9221120237041090560]));
%! assert(from_hex('4000000000000000', 'double'), 2);
%! words = ['7ff8000000000001'; 'fff8000000000002'; '8000000000000000'];
%! assert(from_hex(strjoin(cellstr(words), ','), 'uint64'), ...
%!        typecast(hex2num(words)', 'uint64'));

%!test
%! % Given stored matrix values with n=0, parsing still reaches the public C call.
%! layouts = layout_table();
%! [values, ok] = split_layout(layouts{7, 1}, [0.1 0.03 0 2 5]);
%! assert(ok);
%! [out, err] = ricemath.dynamics.rayleigh_damping_matrix( ...
%!   values.a0, values.a1, values.m, values.k, values.n);
%! assert(isempty(out));
%! assert(err.status, 1281);
%! assert(err.field, 'n');

%!test
%! assert(numel(function_names()), 38);
%! bound = ricemath_dynamics_call('functions')';
%! unbound = setdiff(function_names(), bound);
%! assert(sort(unbound), sort(unbound_names()));
%! assert(sort(setdiff(bound, function_names())), sort(no_row_names()));

%!test
%! tic();
%! fid = fopen(results_path(), 'r');
%! assert(fid >= 0);
%! closer = onCleanup(@() fclose(fid));
%! content = textscan(fid, '%s', 'Delimiter', "\n", 'Whitespace', '');
%! lines = content{1};
%! last = strsplit(lines{end}, ' ');
%! assert(last{1}, 'END');
%! total = str2double(last{2});
%! assert(numel(lines) - 1, total);
%! unbound = unbound_names();
%! seen = {};
%! compared = 0;
%! skipped = 0;
%! diffs = {};
%! for k = 1:(numel(lines) - 1)
%!   fields = ostrsplit(lines{k}, "\t");
%!   if numel(fields) ~= 8 || ~strcmp(fields{1}, 'R')
%!     error('invalid R record on line %d', k);
%!   end
%!   name = function_names(){str2double(fields{3}) + 1};
%!   if any(strcmp(name, unbound))
%!     skipped = skipped + 1;
%!     continue;
%!   end
%!   seen{end + 1} = name;
%!   compared = compared + 1;
%!   why = compare_row(fields);
%!   if ~isempty(why)
%!     diffs{end + 1} = sprintf('line %d (%s): %s', k, name, why);
%!   end
%! end
%! printf('replayed %d lines, skipped %d unbound, %d differences, %.1f s\n', ...
%!        compared, skipped, numel(diffs), toc());
%! for k = 1:min(10, numel(diffs))
%!   printf('%s\n', diffs{k});
%! end
%! assert(compared + skipped, total);
%! assert(numel(diffs), 0);
%! bound = ricemath_dynamics_call('functions')';
%! missing = setdiff(setdiff(bound, no_row_names()), seen);
%! assert(isempty(missing), strjoin(missing, ' '));
