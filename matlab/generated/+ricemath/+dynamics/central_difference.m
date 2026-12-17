function varargout = central_difference(sys, dt, p, init)
    % CENTRAL_DIFFERENCE Central difference: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.
    %   out = ricemath.dynamics.central_difference(sys, dt, p, init)
    %
    %   Inputs: sys, dt, p, init. Real vectors and scalar parameters. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('central_difference', sys, dt, p, init);
end
