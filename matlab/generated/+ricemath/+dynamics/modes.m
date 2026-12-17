function varargout = modes(k, m, n)
    % MODES Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on `NotPositiveDefinite` or `NotConverged`.
    %   out = ricemath.dynamics.modes(k, m, n)
    %
    %   Inputs: k, m, n. Real vectors and scalar parameters. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('modes', k, m, n);
end
