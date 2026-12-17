% EXAMPLE Typical calls of ricemath.dynamics and one error in the two-output form.
%   Run with the MEX file and matlab/src, matlab/generated on the path.
%
%   Copyright (c) 2026 Kevin J. Rice
sys = ricemath.dynamics.sdof_new(2, 0.05);
fprintf('omega = %.12g, zeta = %.12g\n', sys.omega, sys.zeta);
free = ricemath.dynamics.free_response(sys, 1, 0, 0.7);
fprintf('free response: %.12g %.12g %.12g\n', free);
peak = ricemath.dynamics.resonance_peak(0.1);
fprintf('resonance peak: %.12g %.12g\n', peak);
fprintf('zeta from decay: %.12g\n', ricemath.dynamics.zeta_from_decay(1, 0.5, 2));
fprintf('cqc correlation: %.12g\n', ricemath.dynamics.cqc_correlation(1, 0.3));
[value, err] = ricemath.dynamics.sdof_new(-1, 0.1);
fprintf('value is empty: %d\n', isempty(value));
fprintf('status %d, kind %s\n', err.status, err.kind_name);
