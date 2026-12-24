function [result, err] = ricemath_dynamics_uncertain(name, args)
    % RICEMATH_DYNAMICS_UNCERTAIN Call a function with numbers that have an uncertainty.
    %   [result, err] = ricemath_dynamics_uncertain(name, args)
    %
    %   args is a cell array in the order of the plain function. Each real input is a
    %   plain number (exact) or a scalar struct with the fields value and std_dev. The
    %   inputs count as independent. The result has, for each output, a struct with the
    %   fields value, std_dev and gradient; the value has the bits of the plain result.
    %   A function with one output gives these fields directly. The field unavailable
    %   maps the name of an output that is not available to the reason; its value is NaN.
    %   A value near the limit of an input gives the full result and calls warning with the
    %   identifier ricemath:dynamics:near_limit. An array of structs is not in scope.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    err = [];
    text = ricemath_dynamics_mex('uncertain_labels', name);
    if isempty(text)
        error('ricemath:dynamics:invalid_argument', ...
              '%s does not take numbers with an uncertainty', name);
    end
    parts = strsplit(text, '|');
    inputs = strsplit(parts{1}, ' ');
    outputs = strsplit(parts{2}, ' ');
    values = zeros(1, 0);
    devs = zeros(1, 0);
    extra = {};
    for k = 1:numel(args)
        a = args{k};
        if isstruct(a) && isfield(a, 'omega') && isfield(a, 'zeta') && ~isfield(a, 'value')
            [values, devs] = add_measured(values, devs, a.omega);
            [values, devs] = add_measured(values, devs, a.zeta);
        elseif strcmp(name, 'zeta_from_decay') && k == 3
            extra = {a};
        else
            [values, devs] = add_measured(values, devs, a);
        end
    end
    if numel(values) ~= numel(inputs)
        error('ricemath:dynamics:invalid_argument', '%s needs %d inputs', name, numel(inputs));
    end
    [raw, status] = ricemath_dynamics_mex('uncertain', name, values, devs, extra{:});
    if isstruct(status)
        error(['ricemath:dynamics:' status.kind_name], '%s', status.message);
    end
    [entries, unavailable] = read_outputs(raw, inputs, outputs);
    if numel(outputs) == 1 && isstruct(entries.(outputs{1}))
        result = entries.(outputs{1});
    else
        result = entries;
    end
    result.unavailable = unavailable;
end

function [entries, unavailable] = read_outputs(raw, inputs, outputs)
    n = numel(inputs);
    unavailable = struct();
    entries = struct();
    for k = 1:numel(outputs)
        note = raw(k, 3);
        kind = mod(note, 256);
        position = floor(note / 256);
        if kind == 2
            unavailable.(outputs{k}) = 'unavailable';
            entries.(outputs{k}) = NaN;
            continue
        end
        if kind == 1
            warning('ricemath:dynamics:near_limit', ...
                    'near_limit: input %s (output %s)', inputs{position}, outputs{k});
        end
        entries.(outputs{k}) = struct('value', raw(k, 1), 'std_dev', raw(k, 2), ...
                                      'gradient', raw(k, 4:3 + n));
    end
end

function [values, devs] = add_measured(values, devs, a)
    if isstruct(a)
        if numel(a) ~= 1
            error('ricemath:dynamics:invalid_argument', ...
                  'an array of structs is not in scope: give one struct');
        end
        if ~isfield(a, 'value') || ~isfield(a, 'std_dev')
            error('ricemath:dynamics:invalid_argument', ...
                  'a record has the fields value and std_dev');
        end
        v = a.value;
        d = a.std_dev;
    else
        v = a;
        d = 0;
    end
    if ~(isnumeric(v) && isnumeric(d) && isscalar(v) && isscalar(d) && isreal(v) && isreal(d))
        error('ricemath:dynamics:invalid_argument', 'value and std_dev are real numbers');
    end
    values(end + 1) = double(v);
    devs(end + 1) = double(d);
end
