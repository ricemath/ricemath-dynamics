function out = cqc_correlation(beta, zeta)
    % CQC_CORRELATION Returns the equal-damping CQC correlation coefficient.
    %   out = ricemath.dynamics.cqc_correlation(beta, zeta)
    %
    %   Inputs: beta, zeta. Real double or single arrays; scalars are broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles are
    %   in radians. A single input calls the single precision export and gives single.
    %   Output: a real array with the shape of the inputs.
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('cqc_correlation', beta, zeta);
end
