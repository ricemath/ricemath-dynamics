      *> Example: one call from three groups of functions. Build: see cobol/run_tests.sh.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FUNCTIONS-EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMDETAIL.
       COPY RMSDOF.
       01 ST       PIC S9(9) COMP-5.
       01 W        USAGE COMP-2 VALUE 2.
       01 Z        USAGE COMP-2 VALUE 0.
       01 U0       USAGE COMP-2 VALUE 1.
       01 V0       USAGE COMP-2 VALUE 0.
       01 T        USAGE COMP-2 VALUE 1.5707963267948966.
       01 OUT3.
          05 OUT3-V USAGE COMP-2 OCCURS 3 TIMES.
       01 R        USAGE COMP-2 VALUE 1.
       01 OUT5.
          05 OUT5-V USAGE COMP-2 OCCURS 5 TIMES.
       01 RESP.
          05 RESP-V USAGE COMP-2 OCCURS 3 TIMES.
       01 SRSS-OUT USAGE COMP-2.
       01 N        USAGE BINARY-DOUBLE UNSIGNED VALUE 3.
       PROCEDURE DIVISION.
       MAIN.
      *> Group 1: a system and its free shake. Omega is 2, so the period is pi; at t = pi/2 u is -1.
           CALL "rm_dynamics_sdof_new" USING BY VALUE W Z
               BY REFERENCE RM-SDOF RM-DETAIL RETURNING ST
           CALL "rm_dynamics_free_response" USING BY REFERENCE RM-SDOF
               BY VALUE U0 V0 T
               BY REFERENCE OUT3 RM-DETAIL RETURNING ST
           DISPLAY "free_response u = " OUT3-V(1) " status " ST
      *> Group 2: harmonic load. With no damping and r = 0.5 the factor rd is 1 / (1 - 0.25).
           MOVE 0.5 TO R
           CALL "rm_dynamics_harmonic_response" USING BY VALUE Z R
               BY REFERENCE OUT5 RM-DETAIL RETURNING ST
           DISPLAY "harmonic_response rd = " OUT5-V(1) " status " ST
      *> Group 3: combine three modal responses (3, 4 and 12).
           MOVE 3 TO RESP-V(1)
           MOVE 4 TO RESP-V(2)
           MOVE 12 TO RESP-V(3)
           CALL "rm_dynamics_srss" USING BY REFERENCE RESP
               BY VALUE N BY REFERENCE SRSS-OUT RM-DETAIL RETURNING ST
           DISPLAY "srss = " SRSS-OUT " status " ST
           STOP RUN.
