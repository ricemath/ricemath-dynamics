function varargout = sdof_damped_omega(sys)
    % SDOF_DAMPED_OMEGA Returns damped angular frequency, or zero for critical or overdamping.
    %   out = ricemath.dynamics.sdof_damped_omega(sys)
    %
    %   Inputs: sys. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a real array with the shape of the inputs.
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('sdof_damped_omega', sys);
end
