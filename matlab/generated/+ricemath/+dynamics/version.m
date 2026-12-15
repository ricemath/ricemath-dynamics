function out = version()
    % VERSION Returns the version text of the C library.
    %   out = ricemath.dynamics.version()
    %
    %   Output: a character row vector.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('version');
end
