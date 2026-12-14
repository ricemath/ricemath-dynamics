function out = sdof_new(omega, zeta)
    % SDOF_NEW Returns the system from angular frequency and damping ratio.
    %   out = ricemath.dynamics.sdof_new(omega, zeta)
    %
    %   Inputs: omega, zeta. Real double or single arrays; scalars are broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles are
    %   in radians. A single input calls the single precision export and gives single.
    %   Output: a struct with the fields omega and zeta.
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('sdof_new', omega, zeta);
end
