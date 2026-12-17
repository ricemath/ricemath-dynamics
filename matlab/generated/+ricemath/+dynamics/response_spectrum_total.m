function varargout = response_spectrum_total(ag, dt, zeta, periods)
    % RESPONSE_SPECTRUM_TOTAL ag has samples values; periods has `periods_len` values; work has samples triples; out has `periods_len` `[SD,total acceleration]` pairs. Work and earlier rows may change on error.
    %   out = ricemath.dynamics.response_spectrum_total(ag, dt, zeta, periods)
    %
    %   Inputs: ag, dt, zeta, periods. Real vectors and scalar parameters. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('response_spectrum_total', ag, dt, zeta, periods);
end
