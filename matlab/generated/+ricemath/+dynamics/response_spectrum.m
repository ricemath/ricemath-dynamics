function varargout = response_spectrum(ag, dt, zeta, periods)
    % RESPONSE_SPECTRUM Spectrum: ag has `ag_len` time samples; periods has `periods_len` values; out has `periods_len` rows `[SD,PSV,PSA]` in period order. Earlier rows remain written if a later computed omega overflows.
    %   out = ricemath.dynamics.response_spectrum(ag, dt, zeta, periods)
    %
    %   Inputs: ag, dt, zeta, periods. Real vectors and scalar parameters. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('response_spectrum', ag, dt, zeta, periods);
end
