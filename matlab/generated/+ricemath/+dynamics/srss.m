function out = srss(r)
    % SRSS SRSS: r holds n responses in mode order; out holds one combined response.
    %   out = ricemath.dynamics.srss(r)
    %
    %   Inputs: r. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('srss', r);
end
