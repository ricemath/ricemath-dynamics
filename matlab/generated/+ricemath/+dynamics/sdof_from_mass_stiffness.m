function out = sdof_from_mass_stiffness(m, k, c)
    % SDOF_FROM_MASS_STIFFNESS Returns the system from mass, stiffness and viscous damping.
    %   out = ricemath.dynamics.sdof_from_mass_stiffness(m, k, c)
    %
    %   Inputs: m, k, c. Real double or single arrays; scalars are broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles are
    %   in radians. A single input calls the single precision export and gives single.
    %   Output: a struct with the fields omega and zeta.
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('sdof_from_mass_stiffness', m, k, c);
end
