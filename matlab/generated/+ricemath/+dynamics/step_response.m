function varargout = step_response(sys, t)
    % STEP_RESPONSE Returns step response [u, v] per unit static deflection.
    %   out = ricemath.dynamics.step_response(sys, t)
    %
    %   Inputs: sys, t. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: 2 values per element, as the last dimension.
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('step_response', sys, t);
end
