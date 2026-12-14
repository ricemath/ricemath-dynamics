function out = sdof_damped_omega(sys)
    % SDOF_DAMPED_OMEGA Returns damped angular frequency, or zero for critical or overdamping.
    %   out = ricemath.dynamics.sdof_damped_omega(sys)
    %
    %   Inputs: sys. Real double or single arrays; scalars are broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles are
    %   in radians. A single input calls the single precision export and gives single.
    %   Output: a real array with the shape of the inputs.
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('sdof_damped_omega', sys);
end
