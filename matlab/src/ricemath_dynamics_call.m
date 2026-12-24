function varargout = ricemath_dynamics_call(name, varargin)
    % RICEMATH_DYNAMICS_CALL Call the MEX gateway of ricemath.dynamics by function name.
    %   out = ricemath_dynamics_call(name, arg1, ...)
    %   [out, err] = ricemath_dynamics_call(name, arg1, ...)
    %
    %   The wrappers of the namespace ricemath.dynamics call this function. It is a plain
    %   function on the path, because Octave does not find private functions of a
    %   namespace folder.
    %
    %   One output: a C status throws the identifier ricemath:dynamics:<kind name>.
    %   Two outputs: a C status does not throw. out is [] and err is a struct with
    %   status, kind_name, message and the set fields of the detail. On success err is [].
    %
    %   An argument that is a struct with the fields value and std_dev (a number with an
    %   uncertainty) is looked for only when an argument is a struct. The result is then a
    %   struct, see ricemath_dynamics_uncertain.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if any(cellfun(@isstruct, varargin)) && ricemath_dynamics_has_record(varargin)
        [varargout{1:2}] = ricemath_dynamics_uncertain(name, varargin);
        return
    end
    [result, err] = ricemath_dynamics_mex(name, varargin{:});
    if nargout < 2 && isstruct(err)
        error(['ricemath:dynamics:' err.kind_name], '%s', err.message);
    end
    varargout{1} = result;
    if nargout > 1
        varargout{2} = err;
    end
end
