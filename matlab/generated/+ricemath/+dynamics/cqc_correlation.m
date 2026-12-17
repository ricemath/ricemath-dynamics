function varargout = cqc_correlation(beta, zeta)
    % CQC_CORRELATION Returns the equal-damping CQC correlation coefficient.
    %   out = ricemath.dynamics.cqc_correlation(beta, zeta)
    %
    %   Inputs: beta, zeta. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a real array with the shape of the inputs.
    %   Errors: ricemath:dynamics:<kind name> with the Display text of the core error;
    %   [out, err] = ... never throws for a C status: out is [] and err holds the detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_call('cqc_correlation', beta, zeta);
end
