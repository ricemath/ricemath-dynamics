function out = modal_damping_ratios(c, phi, omega2, n)
    % MODAL_DAMPING_RATIOS c,phi have n n values; omega2,zeta have n.
    %   out = ricemath.dynamics.modal_damping_ratios(c, phi, omega2, n)
    %
    %   Inputs: c, phi, omega2, n. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('modal_damping_ratios', c, phi, omega2, n);
end
