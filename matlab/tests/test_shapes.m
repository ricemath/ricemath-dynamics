function test_shapes()
    % TEST_SHAPES Buffer calls preserve C/Rust results and reject invalid storage lengths.
    %   Copyright (c) 2026 Kevin J. Rice
    error('run through run_tests.m');
end

%!test
%! sys = ricemath.dynamics.sdof_new(2, 0.05);
%! out = ricemath.dynamics.newmark(sys, 0.5, 0.25, 0.1, [0 1], [0 0]);
%! assert(size(out), [6 1]);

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
%! check_call('newmark', {struct('omega', 2, 'zeta', 0.05), 0.5, 0.25, 0.1, [0.0 1.0 -0.5], [0.2 0.0]}, ...
%!   '3FC999999999999A 0000000000000000 BFE999999999999A 3FC969696969696A BF9E1E1E1E1E1DFF 3FCB1B1B1B1B1B6C 3FC8B386592BFED3 BFB4E3F302112016 BFF416E9BC8F622A', ...
%!   '3E4CCCCD 00000000 BF4CCCCD 3E4B4B4B BCF0F13F 3E58D818 3E459C32 BDA71F97 BFA0B71C', 5);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('central_difference', {struct('omega', 2, 'zeta', 0.05), 0.1, [0.0 1.0 -0.5], [0.2 0.0]}, ...
%!   '3FC999999999999A 0000000000000000 BFE999999999999A 3FC916872B020C4A BF9D9AD10EE75CD8 3FCC635BC123FE62 3FC8DC212C6D6A7B BFB4B307A4610990 BFF42BD3B0F57EBC', ...
%!   '3E4CCCCD 00000000 BF4CCCCD 3E48B439 BCECD6A0 3E631B0F 3E46E109 BDA5983A BFA15E98', 3);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('piecewise_exact', {struct('omega', 2, 'zeta', 0.05), 0.1, [0.0 1.0 -0.5], [0.2 0.0]}, ...
%!   '3FC999999999999A 0000000000000000 BFE999999999999A 3FC94E10327A8156 BF9DE0155E0CEF80 3FCB86F2F20980A8 3FC8C0A15EA321E2 BFB4EA6B0F500BE0 BFF41D628BED5D98', ...
%!   '3E4CCCCD 00000000 BF4CCCCD 3E4A7080 BCEF0080 3E5C37A0 3E46050B BDA75360 BFA0EB14', 3);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('piecewise_peak', {struct('omega', 2, 'zeta', 0.05), 0.1, [0.0 1.0 -0.5]}, ...
%!   '3F8258DD0FB22B40', ...
%!   '3C12C700', 3);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('response_spectrum', {[0.0 1.0 -0.5], 0.1, 0.05, [0.5 1.0]}, ...
%!   '3F7656C46DE5DDCC 3FB18B8263D503D4 3FEB8F3F11DF6A5A 3F803D6D258D5D2C 3FA9827854F24219 3FD40904E9018CD5', ...
%!   '3BB2B61F 3D8C5C10 3F5C79F4 3C01EB6A 3D4C13C4 3EA04829', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('modes', {[4.0], [1.0], 1}, ...
%!   '4010000000000000 3FF0000000000000', ...
%!   '40800000 3F800000', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('participation', {[1.0], 1, [1.0], [1.0]}, ...
%!   '3FF0000000000000 3FF0000000000000', ...
%!   '3F800000 3F800000', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('srss', {[3.0 4.0]}, ...
%!   '4014000000000000', ...
%!   '40A00000', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('cqc', {[3.0 4.0], [2.0 3.0], 0.05}, ...
%!   '4014868809F088D0', ...
%!   '40A43440', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('rayleigh_damping_matrix', {0.1, 0.02, [1.0], [4.0], 1}, ...
%!   '3FC70A3D70A3D70A', ...
%!   '3E3851EC', 3);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('modal_damping_matrix', {[1.0], [1.0], [4.0], [0.05], 1}, ...
%!   '3FC999999999999A', ...
%!   '3E4CCCCD', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('modal_damping_ratios', {[0.2], [1.0], [4.0], 1}, ...
%!   '3FA999999999999A', ...
%!   '3D4CCCCD', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('newmark_bilinear', {struct('omega', 2, 'zeta', 0.05), 0.1, 0.1, 0.1, [0.0 1.0 -0.5]}, ...
%!   '0000000000000000 0000000000000000 0000000000000000 0000000000000000 3F64141414141415 3FA919191919191A 3FEF5F5F5F5F5F60 3F84141414141415 3F8145FAAF6418CE 3FB215D99D6124E8 BFE1881EB54BE27C 3FA145FAAF6418CE', ...
%!   '00000000 00000000 00000000 00000000 3B20A0A1 3D48C8C8 3F7AFAFA 3C20A0A1 3C0A2FD5 3D90AECC BF0C40F6 3D0A2FD5', 5);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('newmark_mdof', {[1.0], [0.2], [4.0], 1, 0.1, [0.0 1.0 -0.5], [0.2], [0.0]}, ...
%!   '3FC999999999999A 0000000000000000 BFE999999999999A 3FC969696969696A BF9E1E1E1E1E1E00 3FCB1B1B1B1B1B6C 3FC8B386592BFED2 BFB4E3F302112040 BFF416E9BC8F625C', ...
%!   '3E4CCCCD 00000000 BF4CCCCD 3E4B4B4C BCF0F0A0 3E58D9A8 3E459C36 BDA71F48 BFA0B71B', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('energy_history', {struct('omega', 2, 'zeta', 0.05), 0.1, [0.0 1.0 -0.5]}, ...
%!   '0000000000000000 0000000000000000 0000000000000000 0000000000000000 3F541336677BB7B0 3EF9B231284C703D 3ED6FA6D5EC1CAA5 3F6446C99761909A 3F64A49316644DCC 3F1A0F394651EF07 3F2509DEEEEBCAD5 3F6A03963D1D05B4', ...
%!   '00000000 00000000 00000000 00000000 3AA099E6 37CD91CB 36B7D2EA 3B223667 3B252495 38D079EA 39284F2D 3B501CE7', 3);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('input_energy_spectrum', {[0.0 1.0 -0.5], 0.1, 0.05, [0.5 1.0]}, ...
%!   '3F710B219AE4C8CD 3FB75A869E3ABBF6 3F6CA6293ACB5274 3FB568F11DBFA119', ...
%!   '3B88590D 3DBAD435 3B65314A 3DAB4789', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('modal_time_history', {[4.0], [1.0], [1.0], 0.05, [0.0 1.0 -0.5], 0.1, 0}, ...
%!   '0000000000000000 BF5B1DD1881279C0 BF8258DD0FB22B40', ...
%!   '00000000 BAD8EE40 BC12C700', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('modal_force_frf', {[4.0], [1.0], 0.05, [1.0], 1.0}, ...
%!   '3FD53D2B0B53D2B2 BF96A7A5616A7A58', ...
%!   '3EA9E958 BCB53D2C', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('modal_ground_frf', {[4.0], [1.0], [1.0], 0.05, 1.0}, ...
%!   'BFD53D2B0B53D2B2 3F96A7A5616A7A58', ...
%!   'BEA9E958 3CB53D2C', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('response_spectrum_total', {[0.0 1.0 -0.5], 0.1, 0.05, [0.5 1.0]}, ...
%!   '3FA584EEB567410E 3FEBA087E8D794C6 3FA96C5F05FF95D0 3FD6082F7A2C225C', ...
%!   '3D2C2775 3F5D043C 3D4B62F8 3EB0417C', 1);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('ductility_demand', {struct('omega', 2, 'zeta', 0.05), 0.1, 0.1, 0.1, [0.0 1.0 -0.5]}, ...
%!   '3FD597795B3D1F01', ...
%!   '3EACBBCA', 5);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('yield_strength_for_ductility', {struct('omega', 2, 'zeta', 0.05), 2.0, 0.1, 0.1, [0.0 1.0 -0.5]}, ...
%!   '3F9159930D30BC45', ...
%!   '3C8ACC99', 5);

%!test
%! % Expected bits: one run of the Rust function via its C export, f64 and f32.
%! check_call('constant_ductility_spectrum', {[0.0 1.0 -0.5], 0.1, 0.05, 2.0, 0.1, [0.5 1.0]}, ...
%!   '3FD7003FC6049595 3F62A4D5BFE824C8 3FFC1991130CB0CF 3FC201C971AB0830 3F6D311AE2F615EB 3FFEBE0E42F8DA2E', ...
%!   '3EB80200 3B1526AF 3FE0CC88 3E100E4F 3B6988DC 3FF5F06C', 1);
