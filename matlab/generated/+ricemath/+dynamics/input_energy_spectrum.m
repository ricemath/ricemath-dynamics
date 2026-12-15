function out = input_energy_spectrum(ag, dt, zeta, periods)
    % INPUT_ENERGY_SPECTRUM ag has samples values; periods has `periods_len` values; out has `periods_len` pairs. Earlier rows may change on error.
    %   out = ricemath.dynamics.input_energy_spectrum(ag, dt, zeta, periods)
    %
    %   Inputs: ag, dt, zeta, periods. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('input_energy_spectrum', ag, dt, zeta, periods);
end
