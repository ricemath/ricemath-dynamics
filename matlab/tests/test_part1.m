function test_part1()
    % TEST_PART1 Octave tests of the MEX gateway and the generated wrappers (part 1).
    %   Run through run_tests.m. The expected bits come from one run of the Rust library through
    %   the C library: free_response(sdof_new(2, 0.05), 1, 0, 0.7), resonance_peak(0.1) and
    %   zeta_from_decay(1, 0.5, 2).
    %
    %   Copyright (c) 2026 Kevin J. Rice
    error('test_part1 holds test blocks only; run it through run_tests.m');
end

%!function s = bits(x)
%!  s = strjoin(cellstr(dec2hex(typecast(double(x(:)'), 'uint64'), 16))', ' ');
%!endfunction

%!test
%! sys = ricemath.dynamics.sdof_new(2, 0.05);
%! assert(bits(sys.omega), '4000000000000000');
%! assert(bits(sys.zeta), '3FA999999999999A');
%! out = ricemath.dynamics.free_response(sys, 1, 0, 0.7);
%! assert(bits(out), '3FCA608016F75F1E BFFD6E2BE51EB5E4 BFDD35A9DD095FEC');

%!test
%! assert(bits(ricemath.dynamics.resonance_peak(0.1)), '3FEFADAA8F7EED52 401419CB2A4BA1D2');
%! assert(bits(ricemath.dynamics.zeta_from_decay(1, 0.5, 2)), '3FAC32D0659189B7');

%!test
%! zeta = [0.1, 0.2; 0.3, 0.4];
%! out = ricemath.dynamics.cqc_correlation(1, zeta);
%! assert(size(out), size(zeta));
%! one = ricemath.dynamics.cqc_correlation(1, 0.3);
%! assert(out(2, 1), one);
%! sys = ricemath.dynamics.sdof_new(2, 0.05);
%! assert(size(ricemath.dynamics.step_response(sys, [1 2 3])), [1 3 2]);

%!test
%! assert(class(ricemath.dynamics.cqc_correlation(single(1), 0.3)), 'single');
%! assert(class(ricemath.dynamics.cqc_correlation(1, 0.3)), 'double');

%!error <invalid_input> ricemath.dynamics.sdof_new(-1, 0.1)
%!error <real double or single array> ricemath.dynamics.sdof_new('a', 1)

%!test
%! try
%!   ricemath.dynamics.sdof_new(-1, 0.1);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:dynamics:invalid_input');
%! end

%!test
%! text = fileread(fullfile(fileparts(which('run_tests')), '..', '..', 'Cargo.toml'));
%! tok = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.dynamics.version(), tok{1});

%!test
%! names = ricemath_dynamics_call('functions');
%! assert(numel(names) >= 18);
%! for k = 1:numel(names)
%!   wrapper = fullfile('matlab', 'generated', '+ricemath', '+dynamics', [names{k} '.m']);
%!   assert(exist(wrapper, 'file') == 2);
%!   assert(is_function_handle(str2func(['ricemath.dynamics.' names{k}])));
%! end
