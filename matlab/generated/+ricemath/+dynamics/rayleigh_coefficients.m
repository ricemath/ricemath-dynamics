function out = rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j)
    % RAYLEIGH_COEFFICIENTS Returns Rayleigh coefficients [a0, a1].
    %   out = ricemath.dynamics.rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j)
    %
    %   Inputs: omega_i, omega_j, zeta_i, zeta_j. Real double or single arrays; scalars are broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles are
    %   in radians. A single input calls the single precision export and gives single.
    %   Output: 2 values per element, as the last dimension.
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('rayleigh_coefficients', omega_i, omega_j, zeta_i, zeta_j);
end
