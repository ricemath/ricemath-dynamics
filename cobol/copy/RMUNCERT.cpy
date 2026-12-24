      *> Numbers with an uncertainty (optional copybook; a program without uncertainty never copies it).
      *> Each entry ending in -U calls the C function rm_dynamics_<name>_propagate of
      *> ricemath_dynamics_uncertain.h. COBOL passes the arrays by reference:
      *>   CALL RM-U-CNAME USING BY REFERENCE RM-U-VALUE RM-U-STD BY VALUE RM-U-NULL
      *>        BY REFERENCE RM-U-OUT-VALUE RM-U-OUT-STD RM-U-OUT-NOTE RM-U-OUT-GRAD
      *>        RM-DETAIL RETURNING ST
      *> (zeta_from_decay also takes BY VALUE cycles, a BINARY-LONG UNSIGNED, before RM-DETAIL.)
      *> One measured number is RM-U-VALUE(i) with RM-U-STD(i), in the order of the plain call; a
      *> system (omega, zeta) comes first. std_dev 0 is an exact input. RM-U-NULL is a null pointer:
      *> independent inputs. READ RM-U-OUT-NOTE(k) OF EVERY OUTPUT: the status is 0 also when it is not 0.
      *> Note 0: nothing. Otherwise note = kind + 256 * (input position + 1); kind 1 near_limit (the
      *> result is valid), kind 2 unavailable (value and std_dev are NaN). RM-U-NOTE-TEXT-U gives the text.
       01 RM-U-IN-U.
          05 RM-U-VALUE   USAGE COMP-2 OCCURS 8.
          05 RM-U-STD     USAGE COMP-2 OCCURS 8.
       01 RM-U-OUT-U.
          05 RM-U-OUT-VALUE USAGE COMP-2 OCCURS 8.
          05 RM-U-OUT-STD   USAGE COMP-2 OCCURS 8.
          05 RM-U-OUT-NOTE  PIC S9(9) COMP-5 OCCURS 8.
          05 RM-U-OUT-GRAD  USAGE COMP-2 OCCURS 64.
       01 RM-U-NULL        USAGE POINTER VALUE NULL.
       01 RM-U-CNAME       PIC X(64).
       01 RM-U-NOTE-KIND   PIC S9(9) COMP-5.
       01 RM-U-NOTE-INPUT  PIC S9(9) COMP-5.
       01 RM-U-NOTE-PTR    USAGE POINTER.
       01 RM-U-NOTE-TEXT   PIC X(120) BASED.
      *> Status codes added by the uncertain calls.
       01 RM-U-STATUS-CODES-U.
          05 RM-DYNAMICS-BAD-STD-DEV      PIC S9(9) COMP-5 VALUE 8.
          05 RM-DYNAMICS-BAD-CORRELATION  PIC S9(9) COMP-5 VALUE 9.
          05 RM-DYNAMICS-UNAVAILABLE      PIC S9(9) COMP-5 VALUE 10.
          05 RM-NOTE-NEAR-LIMIT           PIC S9(9) COMP-5 VALUE 1.
          05 RM-NOTE-UNAVAILABLE          PIC S9(9) COMP-5 VALUE 2.
      *> Functions in scope (docs/uncertainty-scope.md): name, inputs, outputs.
       01 RM-FUNCTIONS-U-DATA.
          05 FILLER PIC X(36) VALUE "rayleigh_coefficients            0402".
          05 FILLER PIC X(36) VALUE "rayleigh_ratio                   0301".
          05 FILLER PIC X(36) VALUE "zeta_from_decay                  0201".
          05 FILLER PIC X(36) VALUE "zeta_from_half_power             0201".
          05 FILLER PIC X(36) VALUE "cqc_correlation                  0201".
          05 FILLER PIC X(36) VALUE "harmonic_response                0205".
          05 FILLER PIC X(36) VALUE "resonance_peak                   0102".
          05 FILLER PIC X(36) VALUE "free_response                    0503".
          05 FILLER PIC X(36) VALUE "step_response                    0302".
          05 FILLER PIC X(36) VALUE "rectangular_pulse_response       0402".
          05 FILLER PIC X(36) VALUE "ramp_step_response               0402".
          05 FILLER PIC X(36) VALUE "half_sine_pulse_response         0402".
          05 FILLER PIC X(36) VALUE "triangular_pulse_response        0402".
          05 FILLER PIC X(36) VALUE "sdof_new                         0202".
          05 FILLER PIC X(36) VALUE "sdof_from_period                 0202".
          05 FILLER PIC X(36) VALUE "sdof_from_mass_stiffness         0302".
          05 FILLER PIC X(36) VALUE "sdof_period                      0201".
          05 FILLER PIC X(36) VALUE "sdof_damped_omega                0201".
       01 RM-FUNCTIONS-U REDEFINES RM-FUNCTIONS-U-DATA.
          05 RM-FN-U OCCURS 18.
             10 RM-FN-U-NAME   PIC X(32).
             10 RM-FN-U-NIN    PIC 99.
             10 RM-FN-U-NOUT   PIC 99.
       01 RM-FN-U-COUNT PIC 99 VALUE 18.
