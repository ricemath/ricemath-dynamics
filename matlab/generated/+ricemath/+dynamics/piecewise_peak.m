function varargout = piecewise_peak(sys, dt, p)
    % PIECEWISE_PEAK Peak: p has n samples in time order; out holds one peak displacement.
    %   out = ricemath.dynamics.piecewise_peak(sys, dt, p)
    %
    %   Inputs: sys, dt, p. Real vectors and scalar parameters. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('piecewise_peak', sys, dt, p);
end
