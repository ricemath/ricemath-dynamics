function out = resonance_peak(zeta)
    % RESONANCE_PEAK Returns the resonance peak `[r_peak, rd_peak]`.
    %   out = ricemath.dynamics.resonance_peak(zeta)
    %
    %   Inputs: zeta. Real double or single arrays; scalars are broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles are
    %   in radians. A single input calls the single precision export and gives single.
    %   Output: 2 values per element, as the last dimension.
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('resonance_peak', zeta);
end
