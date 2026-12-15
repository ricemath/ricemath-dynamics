function out = newmark(sys, gamma, beta, dt, p, init)
    % NEWMARK Newmark: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.
    %   out = ricemath.dynamics.newmark(sys, gamma, beta, dt, p, init)
    %
    %   Inputs: sys, gamma, beta, dt, p, init. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('newmark', sys, gamma, beta, dt, p, init);
end
