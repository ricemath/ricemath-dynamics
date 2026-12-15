function test_shapes()
    % TEST_SHAPES Buffer calls preserve C/Rust results and reject invalid storage lengths.
    %   Expected SHA-1 digests: hex bits from one Rust run via C, f64 and f32.
    %   Copyright (c) 2026 Kevin J. Rice
    error('run through run_tests.m');
end

%!test
%! try
%!   ricemath.dynamics.newmark(struct('omega', 2, 'zeta', 0.05), ...
%!                             0.5, 0.25, 0.1, [0 1], [0 0 0]);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:dynamics:invalid_argument');
%! end

%!function check_call(name, args, bits64, bits32, bad)
%!  fun = str2func(['ricemath.dynamics.' name]);
%!  wants = {bits64, bits32};
%!  kinds = {'uint64', 'uint32'};
%!  for precision = 1:2
%!    if precision == 2
%!      for j = 1:numel(args)
%!        if isstruct(args{j})
%!          args{j} = struct('omega', single(2), 'zeta', single(0.05));
%!        else
%!          args{j} = single(args{j});
%!        end
%!      end
%!    end
%!    out = fun(args{:});
%!    assert(size(out), [numel(out) 1]);
%!    hex = dec2hex(typecast(out(:)', kinds{precision}), 24 - 8 * precision);
%!    assert(hash('sha1', strjoin(cellstr(hex)', ' ')), wants{precision});
%!    wrong = args;
%!    wrong{bad} = ones(2, 2);
%!    try
%!      fun(wrong{:});
%!      assert(false);
%!    catch err
%!      assert(err.identifier, 'ricemath:dynamics:invalid_argument');
%!    end
%!  end
%!endfunction
%!test
%! cases = { ...
%!   'newmark', {struct('omega', 2, 'zeta', 0.05), 0.5, 0.25, 0.1, [0 1 -0.5], [0.2 0]}, ...
%!     '98f0ba180a6e9332c5916d3be6f2ed4e688b05c5', '3c7fd3b9c48fc501027d11d8e5930f75bf5a896b', 5;
%!   'central_difference', {struct('omega', 2, 'zeta', 0.05), 0.1, [0 1 -0.5], [0.2 0]}, ...
%!     'df6c7f4001be5ba6dc038819b3343d3ee2c38307', '049eefe9b3eb8d73b2dc32b0d8c55251ba5565c1', 3;
%!   'piecewise_exact', {struct('omega', 2, 'zeta', 0.05), 0.1, [0 1 -0.5], [0.2 0]}, ...
%!     '3f57a0de57f33d6257abd62a308743c571b47383', 'a2b29d27dcd3b97540d2a29bd052aada65537121', 3;
%!   'piecewise_peak', {struct('omega', 2, 'zeta', 0.05), 0.1, [0 1 -0.5]}, ...
%!     '17da4e2002fde8d169c0667ebe63b8c58e6f37b7', 'ad450bd4d70a3b17742a0dd4e3266f6c0e8f4fbd', 3;
%!   'response_spectrum', {[0 1 -0.5], 0.1, 0.05, [0.5 1]}, ...
%!     '3dd6224e21aa51da9a6ca7dc4c4d2ab0ea970c2b', '3ba1fada5bb55d3e0a166c58e8632c736f8e0ef4', 1;
%!   'modes', {[4 0 0 9], [1 0 0 1], 2}, ...
%!     '649e7b6ac00f85c4c19bca9255ae238e6c9b776e', '976e3d072b1ed356b5ce59264a12b08931200619', 1;
%!   'participation', {[1 0 0 1], 2, [1 0], [1 1]}, ...
%!     'd12983a7145508058aef9936c105dffd8e53967c', 'e1b7d36c59c4b88c2f9b01a30e6b39d4e55bec4f', 1;
%!   'srss', {[3 4]}, ...
%!     '8a84586abfa8a8776c7ce041d6a28a42f02a291b', '0ea8a0d0a76755e5e477a8bef29b1331aa7e72df', 1;
%!   'cqc', {[3 4], [2 3], 0.05}, ...
%!     '47396f03d1cc297ccc874d4eb45058578b78898b', 'b707ed1176e9c442f7224b97c0c806c546255a76', 1;
%!   'rayleigh_damping_matrix', {0.1, 0.02, [1 0 0 1], [4 0 0 9], 2}, ...
%!     '979c52fe13587e0a687194d8539302cc78cbcd56', '977d6fc72017e0596fc08806dd8c88b032ba00f6', 3;
%!   'modal_damping_matrix', {[1 0 0 1], [1 0 0 1], [4 9], [0.05 0.1], 2}, ...
%!     '36b8c21b7d1dc49c458d49cb96981fe624614f9d', '6a9c7286646ab69a725e54a8fddae0519c90d99c', 1;
%!   'modal_damping_ratios', {[0.2 0 0 0.6], [1 0 0 1], [4 9], 2}, ...
%!     'c061cf9ed80057fba91ad7c17340ff0fc44c46bc', '6891981b8b0e3542827c82bd2136663a502de953', 1;
%!   'newmark_bilinear', {struct('omega', 2, 'zeta', 0.05), 0.1, 0.1, 0.1, [0 1 -0.5]}, ...
%!     '09d066020ea48b89dfa2706dfd39ac39ae64aed1', '843d807d785e0acdd9de679ecb32268b6ff3dec0', 5;
%!   'newmark_mdof', {[1 0 0 1], [0.2 0 0 0.6], [4 0 0 9], 2, 0.1, [0 0 1 0.2 -0.5 0], ...
%!     [0.2 0], [0 0]}, ...
%!     '0fd41820742a04d85c8ff6dbc0123f1ccc09f253', 'd30e64d79a28da67c41f932b9f25e6b8b9bc95e5', 1;
%!   'energy_history', {struct('omega', 2, 'zeta', 0.05), 0.1, [0 1 -0.5]}, ...
%!     '920dee419ff4a74757b24aa8ab85b0c2e83a6de7', 'a1a067b63f5954197b83055f5c0e52a2d774036c', 3;
%!   'input_energy_spectrum', {[0 1 -0.5], 0.1, 0.05, [0.5 1]}, ...
%!     '509c7cd3b2fbbb0d819e6291d8dc23f063d88e6c', 'd0c0aa3a70d16fe465cd86d486ad4d900bb6a9de', 1;
%!   'modal_time_history', {[4 9], [1 0 0 1], [1 2], 0.05, [0 1 -0.5], 0.1, 0}, ...
%!     '92589ea40a439b8f4240e439831e8a74972fefd3', '8978f7a5afa5d87d8bab1caa3d33e2cecb2e8d81', 1;
%!   'modal_force_frf', {[4 9], [1 0 0 1], 0.05, [1 2], 1}, ...
%!     'fbd7fbfaa06d86a2bc6035a0356b60fe02b5ac3a', 'c4806a8468ea543b33086375cbca0eba3260bf7b', 1;
%!   'modal_ground_frf', {[4 9], [1 0 0 1], [1 2], 0.05, 1}, ...
%!     'ee52f00df13e3e9c741f94d129a9ac7481fce7ca', 'bca12a787fee1e96791ae751b6f1fa1508b1eb79', 1;
%!   'response_spectrum_total', {[0 1 -0.5], 0.1, 0.05, [0.5 1]}, ...
%!     '6997cf51d7a3084cecaf4bbc5da1be14edc3d0b1', 'f7a7cab8938b27c0d485db9f4d0d2b850bd98ebc', 1;
%!   'ductility_demand', {struct('omega', 2, 'zeta', 0.05), 0.1, 0.1, 0.1, [0 1 -0.5]}, ...
%!     '088b22d9856af7169cd56e3cf171248d259388ff', 'b4eeb72d9c100b160cabdd7a5103678175fa6623', 5;
%!   'yield_strength_for_ductility', {struct('omega', 2, 'zeta', 0.05), 2, 0.1, 0.1, ...
%!     [0 1 -0.5]}, ...
%!     'd98d1f7979d4d5e31baaa6785f8243c211819918', '65d5adf1ad338dac5e970294e124de2b05fc83af', 5;
%!   'constant_ductility_spectrum', {[0 1 -0.5], 0.1, 0.05, 2, 0.1, [0.5 1]}, ...
%!     '8da0bd01d3a4c2d9cda71a246d26b8651d90c8b4', 'f798b9b50b1693b3a5682f3a339768c3c305b7c4', 1;
%! };
%! for k = 1:size(cases, 1)
%!   check_call(cases{k, :});
%! end

%!test
%! try
%!   ricemath.dynamics.cqc([1 2], [2], 0.05);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:dynamics:invalid_input');
%! end
%!error <must not be empty> ricemath.dynamics.srss([])
%!error <must not be empty> ricemath.dynamics.response_spectrum([0 1], 0.1, 0.05, [])
