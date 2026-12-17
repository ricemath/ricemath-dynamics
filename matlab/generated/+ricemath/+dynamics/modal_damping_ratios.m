function varargout = modal_damping_ratios(c, phi, omega2, n)
    % MODAL_DAMPING_RATIOS c,phi have n n values; omega2,zeta have n.
    %   out = ricemath.dynamics.modal_damping_ratios(c, phi, omega2, n)
    %
    %   Inputs: c, phi, omega2, n. Real vectors and scalar parameters. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('modal_damping_ratios', c, phi, omega2, n);
end
