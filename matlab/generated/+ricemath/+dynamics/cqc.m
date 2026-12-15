function varargout = cqc(r, omega, zeta)
    % CQC CQC: r holds `r_len` responses and omega holds `omega_len` frequencies in matching mode order; out holds one combined response.
    %   out = ricemath.dynamics.cqc(r, omega, zeta)
    %
    %   Inputs: r, omega, zeta. Real vectors and scalar parameters. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('cqc', r, omega, zeta);
end
