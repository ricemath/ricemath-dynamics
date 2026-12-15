function out = energy_history(sys, dt, ag)
    % ENERGY_HISTORY ag has samples values; out has samples rows `[kinetic,strain,damping,input]`.
    %   out = ricemath.dynamics.energy_history(sys, dt, ag)
    %
    %   Inputs: sys, dt, ag. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('energy_history', sys, dt, ag);
end
