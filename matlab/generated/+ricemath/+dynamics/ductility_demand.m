function out = ductility_demand(sys, yield_force, hardening, dt, ag)
    % DUCTILITY_DEMAND ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
    %   out = ricemath.dynamics.ductility_demand(sys, yield_force, hardening, dt, ag)
    %
    %   Inputs: sys, yield_force, hardening, dt, ag. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('ductility_demand', sys, yield_force, hardening, dt, ag);
end
