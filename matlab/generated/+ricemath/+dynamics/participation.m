function out = participation(m, n, phi, iota)
    % PARTICIPATION Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is `[gamma,effective mass]`.
    %   out = ricemath.dynamics.participation(m, n, phi, iota)
    %
    %   Inputs: m, n, phi, iota. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('participation', m, n, phi, iota);
end
