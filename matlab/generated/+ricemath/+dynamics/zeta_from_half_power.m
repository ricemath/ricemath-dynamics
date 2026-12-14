function out = zeta_from_half_power(f1, f2)
    % ZETA_FROM_HALF_POWER Returns damping ratio from displacement half-power frequencies.
    %   out = ricemath.dynamics.zeta_from_half_power(f1, f2)
    %
    %   Inputs: f1, f2. Real double or single arrays; scalars are broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles are
    %   in radians. A single input calls the single precision export and gives single.
    %   Output: a real array with the shape of the inputs.
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('zeta_from_half_power', f1, f2);
end
