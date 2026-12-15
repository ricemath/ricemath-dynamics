function varargout = yield_strength_for_ductility(sys, mu, hardening, dt, ag)
    % YIELD_STRENGTH_FOR_DUCTILITY ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
    %   out = ricemath.dynamics.yield_strength_for_ductility(sys, mu, hardening, dt, ag)
    %
    %   Inputs: sys, mu, hardening, dt, ag. Real vectors and scalar parameters. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('yield_strength_for_ductility', sys, mu, hardening, dt, ag);
end
