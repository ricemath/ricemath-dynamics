function out = step_response(sys, t)
    % STEP_RESPONSE Returns step response [u, v] per unit static deflection.
    %   out = ricemath.dynamics.step_response(sys, t)
    %
    %   Inputs: sys, t. Real double or single arrays; scalars are broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles are
    %   in radians. A single input calls the single precision export and gives single.
    %   Output: 2 values per element, as the last dimension.
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('step_response', sys, t);
end
