      *> Procedure copybook: PERFORM RM-CALL-U with RM-U-FN set to the row of the function in
      *> RM-FUNCTIONS-U. The inputs are in RM-U-VALUE and RM-U-STD (one measured number each, in the
      *> order of the plain call), the outputs in RM-U-OUT-U, the status in RM-U-STATUS. The C names
      *> are literal because a dynamic CALL name is limited to 31 characters.
       RM-CALL-U.
           EVALUATE RM-U-FN
               WHEN 1
                   CALL "rm_dynamics_rayleigh_coefficients_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 2
                   CALL "rm_dynamics_rayleigh_ratio_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 3
                   CALL "rm_dynamics_zeta_from_decay_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       BY VALUE RM-U-CYCLES BY REFERENCE
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 4
                   CALL "rm_dynamics_zeta_from_half_power_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 5
                   CALL "rm_dynamics_cqc_correlation_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 6
                   CALL "rm_dynamics_harmonic_response_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 7
                   CALL "rm_dynamics_resonance_peak_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 8
                   CALL "rm_dynamics_free_response_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 9
                   CALL "rm_dynamics_step_response_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 10
                   CALL "rm_dynamics_rectangular_pulse_response_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 11
                   CALL "rm_dynamics_ramp_step_response_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 12
                   CALL "rm_dynamics_half_sine_pulse_response_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 13
                   CALL "rm_dynamics_triangular_pulse_response_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 14
                   CALL "rm_dynamics_sdof_new_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 15
                   CALL "rm_dynamics_sdof_from_period_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 16
                   CALL "rm_dynamics_sdof_from_mass_stiffness_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 17
                   CALL "rm_dynamics_sdof_period_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN 18
                   CALL "rm_dynamics_sdof_damped_omega_propagate" USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD(1)
                       BY VALUE RM-U-NULL BY REFERENCE
                       RM-U-OUT-VALUE(1) RM-U-OUT-STD(1)
                       RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
                       RM-DETAIL RETURNING RM-U-STATUS
               WHEN OTHER
                   MOVE -1 TO RM-U-STATUS
           END-EVALUATE.
