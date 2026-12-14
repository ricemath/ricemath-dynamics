function out = rayleigh_ratio(a0, a1, omega)
    % RAYLEIGH_RATIO Returns the Rayleigh damping ratio at omega.
    %   out = ricemath.dynamics.rayleigh_ratio(a0, a1, omega)
    %
    %   Inputs: a0, a1, omega. Real double or single arrays; scalars are broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles are
    %   in radians. A single input calls the single precision export and gives single.
    %   Output: a real array with the shape of the inputs.
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('rayleigh_ratio', a0, a1, omega);
end
