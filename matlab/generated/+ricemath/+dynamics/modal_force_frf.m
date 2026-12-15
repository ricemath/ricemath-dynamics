function out = modal_force_frf(omega2, phi, zeta, force, w)
    % MODAL_FORCE_FRF omega2,force have n values; phi has n n; out has n `[real,imaginary]` pairs.
    %   out = ricemath.dynamics.modal_force_frf(omega2, phi, zeta, force, w)
    %
    %   Inputs: omega2, phi, zeta, force, w. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('modal_force_frf', omega2, phi, zeta, force, w);
end
