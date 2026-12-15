function out = constant_ductility_spectrum(ag, dt, zeta, mu, hardening, periods)
    % CONSTANT_DUCTILITY_SPECTRUM ag has samples values; periods has `periods_len`; work has samples quadruples; out has `periods_len` `[yield force,SD,ductility]` triples. Work and earlier rows may change on error.
    %   out = ricemath.dynamics.constant_ductility_spectrum(ag, dt, zeta, mu, hardening, periods)
    %
    %   Inputs: ag, dt, zeta, mu, hardening, periods. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('constant_ductility_spectrum', ag, dt, zeta, mu, hardening, periods);
end
