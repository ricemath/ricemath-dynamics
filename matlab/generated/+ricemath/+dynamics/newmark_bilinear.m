function out = newmark_bilinear(sys, yield_force, hardening, dt, p)
    % NEWMARK_BILINEAR p has samples values; out has samples rows `[u,v,a,plastic displacement]`.
    %   out = ricemath.dynamics.newmark_bilinear(sys, yield_force, hardening, dt, p)
    %
    %   Inputs: sys, yield_force, hardening, dt, p. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('newmark_bilinear', sys, yield_force, hardening, dt, p);
end
