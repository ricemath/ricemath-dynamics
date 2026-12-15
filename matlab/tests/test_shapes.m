function test_shapes()
    % TEST_SHAPES Buffer calls preserve C/Rust results and reject invalid storage lengths.
    %   Copyright (c) 2026 Kevin J. Rice
    error('run through run_tests.m');
end

%!test
%! sys = ricemath.dynamics.sdof_new(2, 0.05);
%! out = ricemath.dynamics.newmark(sys, 0.5, 0.25, 0.1, [0 1], [0 0]);
%! assert(size(out), [6 1]);

%!test
%! try
%!   ricemath.dynamics.newmark(struct('omega', 2, 'zeta', 0.05), ...
%!                             0.5, 0.25, 0.1, [0 1], [0 0 0]);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:dynamics:invalid_argument');
%! end
