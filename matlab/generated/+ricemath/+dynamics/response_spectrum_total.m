function out = response_spectrum_total(ag, dt, zeta, periods)
    % RESPONSE_SPECTRUM_TOTAL ag has samples values; periods has `periods_len` values; work has samples triples; out has `periods_len` `[SD,total acceleration]` pairs. Work and earlier rows may change on error.
    %   out = ricemath.dynamics.response_spectrum_total(ag, dt, zeta, periods)
    %
    %   Inputs: ag, dt, zeta, periods. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('response_spectrum_total', ag, dt, zeta, periods);
end
