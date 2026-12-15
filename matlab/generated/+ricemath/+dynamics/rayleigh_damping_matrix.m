function out = rayleigh_damping_matrix(a0, a1, m, k, n)
    % RAYLEIGH_DAMPING_MATRIX m,k,c have n n values.
    %   out = ricemath.dynamics.rayleigh_damping_matrix(a0, a1, m, k, n)
    %
    %   Inputs: a0, a1, m, k, n. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('rayleigh_damping_matrix', a0, a1, m, k, n);
end
