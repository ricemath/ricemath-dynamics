function varargout = constant_ductility_spectrum(ag, dt, zeta, mu, hardening, periods)
    % CONSTANT_DUCTILITY_SPECTRUM ag has samples values; periods has `periods_len`; work has samples quadruples; out has `periods_len` `[yield force,SD,ductility]` triples. Work and earlier rows may change on error.
    %   out = ricemath.dynamics.constant_ductility_spectrum(ag, dt, zeta, mu, hardening, periods)
    %
    %   Inputs: ag, dt, zeta, mu, hardening, periods. Real vectors and scalar parameters. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('constant_ductility_spectrum', ag, dt, zeta, mu, hardening, periods);
end
