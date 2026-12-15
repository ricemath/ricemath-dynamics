function out = modal_time_history(omega2, phi, gamma, zeta, ag, dt, dof)
    % MODAL_TIME_HISTORY omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error.
    %   out = ricemath.dynamics.modal_time_history(omega2, phi, gamma, zeta, ag, dt, dof)
    %
    %   Inputs: omega2, phi, gamma, zeta, ag, dt, dof. Real double or single arrays; scalars broadcast. A struct
    %   input has the fields omega and zeta. Use one consistent unit system; angles
    %   are in radians. A single input calls the single export and gives single.
    %   Output: a column vector in C order (modes: omega2 followed by phi).
    %   Errors: ricemath:dynamics:<kind name> with the detail text of the C code.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dynamics_call('modal_time_history', omega2, phi, gamma, zeta, ag, dt, dof);
end
