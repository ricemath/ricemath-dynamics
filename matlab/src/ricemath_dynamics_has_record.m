function found = ricemath_dynamics_has_record(args)
    % RICEMATH_DYNAMICS_HAS_RECORD True when an argument is a record of a measured number.
    %   found = ricemath_dynamics_has_record(args)
    %
    %   A record is a struct with the fields value and std_dev. A system struct has the
    %   fields omega and zeta; its fields can be records.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    found = false;
    for k = 1:numel(args)
        a = args{k};
        if ~isstruct(a)
            continue
        end
        if isfield(a, 'value') || isfield(a, 'std_dev')
            found = true;
            return
        end
        if isfield(a, 'omega') && isfield(a, 'zeta') && ...
                (isstruct(a(1).omega) || isstruct(a(1).zeta))
            found = true;
            return
        end
    end
end
