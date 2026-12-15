function varargout = rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j)
    % RAYLEIGH_COEFFICIENTS Returns Rayleigh coefficients [a0, a1].
    %   out = ricemath.dynamics.rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j)
    %
    %   Inputs: omega_i, omega_j, zeta_i, zeta_j. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: 2 values per element, as the last dimension.
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('rayleigh_coefficients', omega_i, omega_j, zeta_i, zeta_j);
end
