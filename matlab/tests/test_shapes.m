function test_shapes()
    % TEST_SHAPES Buffer calls preserve C/Rust results and reject invalid storage lengths.
    %   Expected SHA-256 digests: hex bits from one Rust run via C, f64 and f32.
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
%!  for precision = 1:2
%!    want = bits64;
%!    kind = 'uint64';
%!    width = 16;
%!    if precision == 2
%!      want = bits32;
%!      kind = 'uint32';
%!      width = 8;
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
%!    assert(strjoin(cellstr(dec2hex(typecast(out(:)', kind), width))', ' '), want);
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
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('newmark', {struct('omega', 2, 'zeta', 0.05), 0.5, 0.25, 0.1, [0 1 -0.5], ...
%!   [0.2 0]}, ...
%!   'cde8e4bd24db21a9d79cf648919017b571caab6eb3ea266617bc701fb9bf8a32', ...
%!   'd8ba01cf70577044afe67deb42c367eaf617f63cbdca26b8e4a99d5d4a46645d', 5);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('central_difference', {struct('omega', 2, 'zeta', 0.05), 0.1, [0 1 -0.5], ...
%!   [0.2 0]}, ...
%!   'f0cf0619951cc763cead929d75fc8b0a4e38ad0cfdc29ece54b3d4b7f1dad178', ...
%!   '082bc130220a860f99ed03f84e640d9fbb2545d3206eb0f39a9619f8b3550aa2', 3);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('piecewise_exact', {struct('omega', 2, 'zeta', 0.05), 0.1, [0 1 -0.5], [0.2 0]}, ...
%!   '6a423f86c98098e61ce0647a474863e91eca26ddfcbb0575502248b44b9ca8ee', ...
%!   '5af1674c2d838feceea99a97bb60081668ea64c8b8353153df13a2e4ca861b01', 3);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('piecewise_peak', {struct('omega', 2, 'zeta', 0.05), 0.1, [0 1 -0.5]}, ...
%!   '7003d9000a8b5bd4ab882292cefde1438f7cf5c038b74bfd3c46e813b5d17441', ...
%!   '8c758efb1021af75814e8eab668c5303cc4a2090af4323990dd6f2d07859b9e2', 3);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('response_spectrum', {[0 1 -0.5], 0.1, 0.05, [0.5 1]}, ...
%!   '3a96f744d65d073a6e2fffd987e7269ae6415fa2a7a59baebf5d636ada053d36', ...
%!   '659b6eea512ac2e7ad9d9a98a0032a1f8106297ee45f728ba21653653b7470ee', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('modes', {[4 0 0 9], [1 0 0 1], 2}, ...
%!   'c84a8e66835692b809a5d6da74f64b730d58641c3c30292b4a4de0759412f345', ...
%!   '1932ed00e709a1fde7ec029ad23cda8535a35b7b80939930e5e7d533a8ab3558', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('participation', {[1 0 0 1], 2, [1 0 0 1], [1 1]}, ...
%!   'cb6ff83645aca37e600c63c55cc00d860b42c8a5e743f6d68565d9fc0518df49', ...
%!   'ec96ca9f28b2fa88dd9b036e8b2d2bbaed98fa5584c674bc5a3e8d59eca22c1c', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('srss', {[3 4]}, ...
%!   '5c399a544777c03bbd368a8ceac9936fc695b1ebb72a750212a181a21274336e', ...
%!   '1f89e8f060b5ac6c7a7721f7a3cec5bac618be8a78567f0bb5075d8b036784ed', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('cqc', {[3 4], [2 3], 0.05}, ...
%!   '84bfda8bd048bcb153cbc23f05596df5049a0cc94ecfb3c5134c08111ccd1866', ...
%!   'b4b657c0a436e7c82b702a164e47bfd8115d291a2c6a8ad5da1ba76471d6df25', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('rayleigh_damping_matrix', {0.1, 0.02, [1 0 0 1], [4 0 0 9], 2}, ...
%!   '922b8a7faab4a3a92a1ad742f7398a5e5ae89e781eedb9b8bf0df4b49b513130', ...
%!   '1b4e7699f90f589ea0ac2b5b855c10c280e2590ac7e77c14ac56e2c426f6865c', 3);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('modal_damping_matrix', {[1 0 0 1], [1 0 0 1], [4 9], [0.05 0.1], 2}, ...
%!   '742cb40b22dcee5a13704ce7a92a56f633087e5a5d8f0aec376edff8653a79e8', ...
%!   'ffdc5ff1dcae684137e91c6db9f3dfd1970c25ee0001b060a3228abb90a44bd5', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('modal_damping_ratios', {[0.2 0 0 0.6], [1 0 0 1], [4 9], 2}, ...
%!   'df96b42540096b9c3a4f4f19da29e865ba1b7ae5514839aedf7d28e524604209', ...
%!   '31c1640cc09b31043557b8084bb83bb3c3d3c060942be3fbf46e3c6812bf9907', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('newmark_bilinear', {struct('omega', 2, 'zeta', 0.05), 0.1, 0.1, 0.1, [0 1 -0.5]}, ...
%!   '369d8b14af0e56023e6cfdcad16329ea8aab5e8d1352930324d6822f2ff7276e', ...
%!   'a4ac4a6c79d71b24b5ed8335508f3fd68d7d7cace07f1d360bcd331846515287', 5);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('newmark_mdof', {[1 0 0 1], [0.2 0 0 0.6], [4 0 0 9], 2, 0.1, ...
%!   [0 0 1 0.2 -0.5 0], [0.2 0], [0 0]}, ...
%!   '95abb1f509bb4868de8a0637ffe9059bedeccf0841f7b7b19a028a7e447b1271', ...
%!   '0d3d028b05f1b14b0a0396235015188fa4c85a93b5040595b8371d57be347521', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('energy_history', {struct('omega', 2, 'zeta', 0.05), 0.1, [0 1 -0.5]}, ...
%!   '01fdbf996d0bc07108fe5c4b3334e7d702ddf3ab6f4e136967004af4b7169d5f', ...
%!   'ea6b1c6ddd53fef6a380d469ad6c96c842a6dfd283692fac163afc11ece040d9', 3);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('input_energy_spectrum', {[0 1 -0.5], 0.1, 0.05, [0.5 1]}, ...
%!   '359c361f3642096974d95497f195ee46a65c48acde0650541770747059d49bf3', ...
%!   '94e009c727c8dedca8674f69cbce3924404277ade6a0a4f74680b3892eb58ced', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('modal_time_history', {[4 9], [1 0 0 1], [1 2], 0.05, [0 1 -0.5], 0.1, 0}, ...
%!   'e43e7750fa1f8518cabd39107ff83ccb7db2bfdad7ae3aeae642e5287c0e886f', ...
%!   'f896bc11a45442f5007331c1dced73ee2f0c96ffae70192e1f3e4da7a0e021c7', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('modal_force_frf', {[4 9], [1 0 0 1], 0.05, [1 2], 1}, ...
%!   '03b1123b69064f56fe81ed786128c1e81a984dbae3ac54d4205831e5a81e8417', ...
%!   'df1a4fef58cbe9de83a154cae4239ce7c1f4755104910a921fef88d0a6f7af08', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('modal_ground_frf', {[4 9], [1 0 0 1], [1 2], 0.05, 1}, ...
%!   '82002f3340adc7b31360bd0f338a4a05e4cb13a74740b5cb82d213f703dc65ef', ...
%!   'c7369a634157693a2bb0d849beabb670cdbfff165a0b6975d90987e7773d6837', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('response_spectrum_total', {[0 1 -0.5], 0.1, 0.05, [0.5 1]}, ...
%!   '176a6ac930a6df214fc1cfa932371194929be945ba2e61c36c3c55224ac315ee', ...
%!   '57113b3c5f2439840e962cc35f573a546a9e77bd2f513d1980fee30e93f258d6', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('ductility_demand', {struct('omega', 2, 'zeta', 0.05), 0.1, 0.1, 0.1, [0 1 -0.5]}, ...
%!   '9036a037ff3dc2262540ca9babc3d06f636c9aeb013ef403eaea50e48030d236', ...
%!   '7c7189968622014ea9f5c626866fe7d22e334f180a75645d09adc7966178902c', 5);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('yield_strength_for_ductility', {struct('omega', 2, 'zeta', 0.05), 2, 0.1, ...
%!   0.1, [0 1 -0.5]}, ...
%!   '36b5b358c1305668e9f64a8cc3f62a4bc08e2261fbe5f948a82d48d55b4f2138', ...
%!   '4aa6cddf6ca6f527e088216c4a601a006c1975ab052f98ed9a4d2575af18c82c', 5);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('constant_ductility_spectrum', {[0 1 -0.5], 0.1, 0.05, 2, 0.1, [0.5 1]}, ...
%!   'cb41516c7109455ee16404f7e117cd1fb5513dbe3da0f318f9e33dfc913cc91d', ...
%!   '980435db00ec55dbcc464328f583b59100f239a0e252eef1912a5983c4504ca3', 1);
%!error <must not be empty> ricemath.dynamics.srss([])
%!error <must not be empty> ricemath.dynamics.response_spectrum([0 1], 0.1, 0.05, [])
