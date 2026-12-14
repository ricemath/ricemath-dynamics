function out = sdof_from_period(period, zeta)
    % SDOF_FROM_PERIOD Returns the system from period and damping ratio.
    %   out = ricemath.dynamics.sdof_from_period(period, zeta)
    %
    %   Inputs: period, zeta. Real double or single arrays; scalars are broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles are
    %   in radians. A single input calls the single precision export and gives single.
    %   Output: a struct with the fields omega and zeta.
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('sdof_from_period', period, zeta);
end
