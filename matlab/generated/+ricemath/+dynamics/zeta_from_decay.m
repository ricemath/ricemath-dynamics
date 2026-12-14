function out = zeta_from_decay(u_first, u_last, cycles)
    % ZETA_FROM_DECAY Returns damping ratio from free decay peaks separated by cycles.
    %   out = ricemath.dynamics.zeta_from_decay(u_first, u_last, cycles)
    %
    %   Inputs: u_first, u_last, cycles. Real double or single arrays; scalars are broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles are
    %   in radians. A single input calls the single precision export and gives single.
    %   Output: a real array with the shape of the inputs.
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('zeta_from_decay', u_first, u_last, cycles);
end
