function out = harmonic_response(zeta, r)
    % HARMONIC_RESPONSE Returns harmonic factors [rd, phase, rv, ra, tr].
    %   out = ricemath.dynamics.harmonic_response(zeta, r)
    %
    %   Inputs: zeta, r. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: 5 values per element, as the last dimension.
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('harmonic_response', zeta, r);
end
