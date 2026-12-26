      *> Example: a plain call and an uncertain call of rayleigh_ratio, then the note of an output.
      *> Build: see cobol/run_tests.sh. Exit code 1 when a check fails.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN-EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMDETAIL.
       COPY RMUNCERT.
       01 ST       PIC S9(9) COMP-5.
       01 PLAIN    USAGE COMP-2.
       01 A0       USAGE COMP-2 VALUE 0.5.
       01 A1       USAGE COMP-2 VALUE 0.002.
       01 W        USAGE COMP-2 VALUE 10.
       01 N-FAIL   PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
      *> 1. The plain call: no uncertainty.
           CALL "rm_dynamics_rayleigh_ratio" USING BY VALUE A0 A1 W
               BY REFERENCE PLAIN RM-DETAIL RETURNING ST
           DISPLAY "plain:     " PLAIN
      *> 2. The uncertain call: one measured number (value, std_dev) for each input, same order.
           MOVE 2 TO RM-U-FN
           MOVE 0.5 TO RM-U-VALUE(1)
           MOVE 0.01 TO RM-U-STD(1)
           MOVE 0.002 TO RM-U-VALUE(2)
           MOVE 0.0001 TO RM-U-STD(2)
           MOVE 10 TO RM-U-VALUE(3)
           MOVE 0 TO RM-U-STD(3)
           PERFORM RM-CALL-U
           DISPLAY "uncertain: " RM-U-OUT-VALUE(1) " +/- "
               RM-U-OUT-STD(1) " note " RM-U-OUT-NOTE(1)
           IF RM-U-STATUS NOT = 0 OR RM-U-OUT-VALUE(1) NOT = PLAIN
               DISPLAY "FAIL: value differs from the plain call"
               MOVE 1 TO N-FAIL
           END-IF
      *> 3. A near_limit note: zeta - 2 std_dev is below 0. The status is 0, the note is not.
           MOVE 7 TO RM-U-FN
           MOVE 0.05 TO RM-U-VALUE(1)
           MOVE 0.03 TO RM-U-STD(1)
           PERFORM RM-CALL-U
           DISPLAY "status " RM-U-STATUS " note " RM-U-OUT-NOTE(1)
           IF RM-U-STATUS NOT = 0 OR RM-U-OUT-NOTE(1) = 0
               DISPLAY "FAIL: near_limit note expected"
               MOVE 1 TO N-FAIL
           ELSE
               DIVIDE RM-U-OUT-NOTE(1) BY 256 GIVING RM-U-NOTE-INPUT
                   REMAINDER RM-U-NOTE-KIND
               DISPLAY "kind " RM-U-NOTE-KIND " input " RM-U-NOTE-INPUT
               IF RM-U-NOTE-KIND NOT = RM-NOTE-NEAR-LIMIT
                   MOVE 1 TO N-FAIL
               END-IF
               CALL "rm_dynamics_note_text" USING
                   BY VALUE RM-U-OUT-NOTE(1) RETURNING RM-U-NOTE-PTR
               CALL "puts" USING BY VALUE RM-U-NOTE-PTR
           END-IF
      *> 4. A negative std_dev is an error that names std_dev.
           MOVE -0.1 TO RM-U-STD(1)
           PERFORM RM-CALL-U
           CALL "rm_dynamics_error_kind" USING BY VALUE RM-U-STATUS
               RETURNING RM-U-NOTE-KIND
           DISPLAY "bad std_dev status " RM-U-STATUS " kind "
               RM-U-NOTE-KIND
           IF RM-U-NOTE-KIND NOT = RM-DYNAMICS-BAD-STD-DEV
               MOVE 1 TO N-FAIL
           END-IF
      *> CALL sets RETURN-CODE to the value of the C function (puts gives a length).
           MOVE 0 TO RETURN-CODE
           IF N-FAIL = 1
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       COPY RMUNCALL.
