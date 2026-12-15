function test_errors()
    % TEST_ERRORS Octave tests of the two output forms for one error of every kind in the fixtures.
    %   Kinds held by the fixtures: invalid_input, unstable and not_positive_definite.
    %   Run through run_tests.m.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    error('test_errors holds test blocks only; run it through run_tests.m');
end

%!function varargout = invalid_call()
%!  [varargout{1:max(nargout, 1)}] = ricemath.dynamics.sdof_new(-1, 0.1);
%!endfunction

%!function varargout = unstable_call()
%!  sys = ricemath.dynamics.sdof_new(10, 0.05);
%!  [varargout{1:max(nargout, 1)}] = ricemath.dynamics.central_difference(sys, 1, [1 2 3], [0 0]);
%!endfunction

%!function varargout = indefinite_call()
%!  [varargout{1:max(nargout, 1)}] = ricemath.dynamics.modes([2 0 0 2], [1 0 0 -1], 2);
%!endfunction

%!function id = thrown_id(fun)
%!  id = '';
%!  try
%!    fun();
%!  catch caught
%!    id = caught.identifier;
%!  end
%!endfunction

%!test
%! [r, err] = invalid_call();
%! assert(isempty(r));
%! assert(err.kind_name, 'invalid_input');
%! assert(mod(err.status, 256), 1);
%! assert(err.field, 'omega');
%! assert(ischar(err.reason) && ~isempty(err.reason));
%! assert(strncmp(err.message, 'invalid input omega: ', 21));

%!test
%! assert(thrown_id(@invalid_call), 'ricemath:dynamics:invalid_input');
%! try
%!   ricemath.dynamics.sdof_new(-1, 0.1);
%!   assert(false);
%! catch caught
%!   [~, err] = invalid_call();
%!   assert(caught.message, err.message);
%! end

%!test
%! [r, err] = unstable_call();
%! assert(isempty(r));
%! assert(err.kind_name, 'unstable');
%! assert(err.status, 2);
%! assert(err.expected_value, 0.2);
%! assert(err.message, 'unstable: dt must be less than 0.2');
%! assert(isfield(err, 'expected_value') && ~isfield(err, 'index'));

%!test
%! assert(thrown_id(@unstable_call), 'ricemath:dynamics:unstable');

%!test
%! [r, err] = indefinite_call();
%! assert(isempty(r));
%! assert(err.kind_name, 'not_positive_definite');
%! assert(err.status, 3);
%! assert(any(err.index == [0 1]));
%! assert(strncmp(err.message, 'mass matrix not positive definite at column ', 44));

%!test
%! assert(thrown_id(@indefinite_call), 'ricemath:dynamics:not_positive_definite');

%!test
%! [r, err] = ricemath.dynamics.resonance_peak(0.1);
%! assert(isempty(err));
%! assert(numel(r), 2);
%! assert(ricemath.dynamics.resonance_peak(0.1), r);
