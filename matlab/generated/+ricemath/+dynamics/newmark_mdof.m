function out = newmark_mdof(m, c, k, n, dt, p, u0, v0)
    % NEWMARK_MDOF m,c,k have n n values; u0,v0 have n; p has `p_len` values (sample-major); out has 3 `p_len` values; work has `newmark_mdof_work_len(n)`. Work may change on error.
    %   out = ricemath.dynamics.newmark_mdof(m, c, k, n, dt, p, u0, v0)
    %
    %   Inputs: m, c, k, n, dt, p, u0, v0. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('newmark_mdof', m, c, k, n, dt, p, u0, v0);
end
