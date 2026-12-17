function varargout = srss(r)
    % SRSS SRSS: r holds n responses in mode order; out holds one combined response.
    %   out = ricemath.dynamics.srss(r)
    %
    %   Inputs: r. Real vectors and scalar parameters. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('srss', r);
end
