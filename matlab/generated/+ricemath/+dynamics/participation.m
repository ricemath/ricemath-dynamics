function varargout = participation(m, n, phi, iota)
    % PARTICIPATION Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is `[gamma,effective mass]`.
    %   out = ricemath.dynamics.participation(m, n, phi, iota)
    %
    %   Inputs: m, n, phi, iota. Real vectors and scalar parameters. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('participation', m, n, phi, iota);
end
