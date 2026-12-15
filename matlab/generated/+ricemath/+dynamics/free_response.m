function varargout = free_response(sys, u0, v0, t)
    % FREE_RESPONSE Returns free vibration [u, v, a] at time t.
    %   out = ricemath.dynamics.free_response(sys, u0, v0, t)
    %
    %   Inputs: sys, u0, v0, t. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: 3 values per element, as the last dimension.
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('free_response', sys, u0, v0, t);
end
