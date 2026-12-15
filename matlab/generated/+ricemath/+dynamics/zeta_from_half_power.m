function varargout = zeta_from_half_power(f1, f2)
    % ZETA_FROM_HALF_POWER Returns damping ratio from displacement half-power frequencies.
    %   out = ricemath.dynamics.zeta_from_half_power(f1, f2)
    %
    %   Inputs: f1, f2. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a real array with the shape of the inputs.
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('zeta_from_half_power', f1, f2);
end
