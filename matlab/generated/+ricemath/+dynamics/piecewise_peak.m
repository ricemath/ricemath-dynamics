function out = piecewise_peak(sys, dt, p)
    % PIECEWISE_PEAK Peak: p has n samples in time order; out holds one peak displacement.
    %   out = ricemath.dynamics.piecewise_peak(sys, dt, p)
    %
    %   Inputs: sys, dt, p. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('piecewise_peak', sys, dt, p);
end
