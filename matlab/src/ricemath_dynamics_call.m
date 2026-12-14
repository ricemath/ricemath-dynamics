function varargout = ricemath_dynamics_call(name, varargin)
    % RICEMATH_DYNAMICS_CALL Call the MEX gateway of ricemath.dynamics by function name.
    %   out = ricemath_dynamics_call(name, arg1, ...)
    %
    %   The wrappers of the namespace ricemath.dynamics call this function. It is a plain
    %   function on the path, because Octave does not find private functions of a
    %   namespace folder.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_dynamics_mex(name, varargin{:});
end
