      *> Replay of tests/fixtures/cases.tsv (f64) or cases_f32.tsv (f32) against
      *> the C library, through CALL. Usage: replay <file> <64|32>
      *> A row passes when |y - o| <= k * eps * scale, or when an error row
      *> returns the expected error kind. Exit code 1 on any mismatch.
      *> A C float passed BY VALUE travels in the low 4 bytes of a COMP-2
      *> item (ARG-D32); this holds on x86-64 and AArch64.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD CASES.
       01 CASE-LINE PIC X(6000).
       WORKING-STORAGE SECTION.
       COPY RMDETAIL.
       COPY RMSDOF.
       01 WS-PATH      PIC X(512).
       01 WS-MODE      PIC X(8).
       01 WS-EOF       PIC 9 VALUE 0.
       01 WS-EPS       USAGE COMP-2.
       01 F-FUNC       PIC X(40).
       01 F-METHOD     PIC X(40).
       01 F-CASE       PIC X(60).
       01 F-ARGS       PIC X(5000).
       01 F-REC        PIC X(40).
       01 F-IDX        PIC X(20).
       01 F-ERR        PIC X(60).
       01 F-O          PIC X(40).
       01 F-SCALE      PIC X(40).
       01 F-K          PIC X(40).
       01 G-KEY        PIC X(5200) VALUE SPACES.
       01 G-KEY-NEW    PIC X(5200).
       01 G-FUNC       PIC X(40).
       01 G-ARGS       PIC X(5000).
       01 G-ERR        PIC X(60).
       01 G-COUNT      PIC 9(4) VALUE 0.
       01 G-ROWS.
          05 G-ROW OCCURS 16.
             10 G-IDX    PIC 9(4).
             10 G-O      USAGE COMP-2.
             10 G-SCALE  USAGE COMP-2.
             10 G-K      USAGE COMP-2.
       01 ARGS-T.
          05 ARG   USAGE COMP-2 OCCURS 128.
       01 ARGS32.
          05 ARGF OCCURS 128.
             10 ARG-F32  USAGE COMP-1.
             10 ARG-PAD  PIC X(4) VALUE LOW-VALUE.
       01 ARGS32D REDEFINES ARGS32.
          05 ARG-D32 USAGE COMP-2 OCCURS 128.
       01 ARR32.
          05 FARR USAGE COMP-1 OCCURS 128.
       01 OUT-T.
          05 OUT   USAGE COMP-2 OCCURS 8.
       01 OUT32-T.
          05 OUT32 USAGE COMP-1 OCCURS 8.
       01 NARGS        PIC 9(4).
       01 PTR          PIC 9(5).
       01 TOK          PIC X(60).
       01 BUF          PIC X(80).
       01 FMT          PIC X(4) VALUE X"256C6600".
       01 PV           USAGE COMP-2.
       01 I            PIC 9(4).
       01 IX1          PIC 9(4).
       01 IX2          PIC 9(4).
       01 N8           USAGE BINARY-DOUBLE UNSIGNED.
       01 CYC          USAGE BINARY-LONG UNSIGNED.
       01 ST           PIC S9(9) COMP-5.
       01 KIND         PIC S9(9) COMP-5.
       01 WANT-KIND    PIC S9(9) COMP-5.
       01 DIFF         USAGE COMP-2.
       01 TOL        USAGE COMP-2.
       01 YV           USAGE COMP-2.
       01 WV           USAGE COMP-2.
       01 TINY         USAGE COMP-2 VALUE 1.0E-60.
       01 NTINY        USAGE COMP-2 VALUE -1.0E-60.
       01 N-GROUPS     PIC 9(6) VALUE 0.
       01 N-ROWS       PIC 9(6) VALUE 0.
       01 N-ERR-ROWS   PIC 9(6) VALUE 0.
       01 N-SKIP       PIC 9(6) VALUE 0.
       01 N-FAIL       PIC 9(6) VALUE 0.
       01 WS-SKIPPED   PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           ACCEPT WS-MODE FROM ARGUMENT-VALUE
           IF WS-MODE = "32"
               MOVE 1.1920928955078125E-07 TO WS-EPS
           ELSE
               MOVE 2.220446049250313E-16 TO WS-EPS
           END-IF
           OPEN INPUT CASES
           PERFORM UNTIL WS-EOF = 1
               READ CASES
                   AT END MOVE 1 TO WS-EOF
                   NOT AT END PERFORM TAKE-LINE
               END-READ
           END-PERFORM
           CLOSE CASES
           PERFORM RUN-GROUP
           DISPLAY "replay f" WS-MODE ": " N-GROUPS " cases, " N-ROWS
               " rows checked, " N-ERR-ROWS " error rows, " N-SKIP
               " rows of other functions skipped, " N-FAIL " failed"
           IF N-FAIL > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       TAKE-LINE.
           IF CASE-LINE(1:1) = "#" OR CASE-LINE(1:8) = "function"
               EXIT PARAGRAPH
           END-IF
           UNSTRING CASE-LINE DELIMITED BY X"09" INTO F-FUNC F-METHOD
               F-CASE F-ARGS F-REC F-IDX F-ERR F-O F-SCALE F-K
           END-UNSTRING
           MOVE SPACES TO G-KEY-NEW
           STRING F-FUNC DELIMITED BY SPACE "|" F-CASE DELIMITED BY SPACE
               "|" F-ARGS DELIMITED BY SIZE INTO G-KEY-NEW
           END-STRING
           IF G-KEY-NEW NOT = G-KEY
               PERFORM RUN-GROUP
               MOVE G-KEY-NEW TO G-KEY
               MOVE F-FUNC TO G-FUNC
               MOVE F-ARGS TO G-ARGS
               MOVE F-ERR TO G-ERR
               MOVE 0 TO G-COUNT
           END-IF
           ADD 1 TO G-COUNT
           COMPUTE G-IDX(G-COUNT) = FUNCTION NUMVAL(F-IDX)
           MOVE F-O TO TOK
           PERFORM PARSE-ONE
           MOVE PV TO G-O(G-COUNT)
           MOVE F-SCALE TO TOK
           PERFORM PARSE-ONE
           MOVE PV TO G-SCALE(G-COUNT)
           MOVE F-K TO TOK
           PERFORM PARSE-ONE
           MOVE PV TO G-K(G-COUNT)
           .
       RUN-GROUP.
           IF G-COUNT = 0
               EXIT PARAGRAPH
           END-IF
           PERFORM PARSE-ARGS
           MOVE 0 TO WS-SKIPPED
           MOVE 0 TO ST
           IF WS-MODE = "32"
               PERFORM CALL-F32
           ELSE
               PERFORM CALL-F64
           END-IF
           IF WS-SKIPPED = 1
               ADD G-COUNT TO N-SKIP
               MOVE 0 TO G-COUNT
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO N-GROUPS
           IF G-ERR(1:1) NOT = "-"
               ADD 1 TO N-ERR-ROWS
               EVALUATE TRUE
                   WHEN G-ERR(1:12) = "InvalidInput" MOVE 1 TO WANT-KIND
                   WHEN G-ERR(1:8) = "Unstable" MOVE 2 TO WANT-KIND
                   WHEN OTHER MOVE 3 TO WANT-KIND
               END-EVALUATE
               CALL "rm_dynamics_error_kind" USING BY VALUE ST
                   RETURNING KIND
               IF KIND NOT = WANT-KIND
                   ADD 1 TO N-FAIL
                   DISPLAY "FAIL " FUNCTION TRIM(G-FUNC) " status " ST
                       " want kind " WANT-KIND
               END-IF
           ELSE
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > G-COUNT
                   ADD 1 TO N-ROWS
                   IF ST NOT = 0
                       ADD 1 TO N-FAIL
                       DISPLAY "FAIL " FUNCTION TRIM(G-FUNC) " args " FUNCTION TRIM(G-ARGS(1:60)) " a1 " ARG(1) " a2 " ARG(2) " status "
                           ST
                   ELSE
                       IF WS-MODE = "32"
                           MOVE OUT32(G-IDX(I) + 1) TO YV
                       ELSE
                           MOVE OUT(G-IDX(I) + 1) TO YV
                       END-IF
                       MOVE G-O(I) TO WV
      *> A value below 1E-60 is zero here: the decimal arithmetic of the
      *> COBOL runtime cannot hold a difference of such a size.
                       IF YV < TINY AND YV > NTINY
                           MOVE 0 TO YV
                       END-IF
                       IF WV < TINY AND WV > NTINY
                           MOVE 0 TO WV
                       END-IF
                       COMPUTE DIFF = FUNCTION ABS(YV - WV)
                       COMPUTE TOL = G-K(I) * WS-EPS * G-SCALE(I)
                       IF DIFF > TOL
                           ADD 1 TO N-FAIL
                           DISPLAY "FAIL " FUNCTION TRIM(G-FUNC) " idx "
                               G-IDX(I) " got " YV " want " G-O(I) " tol " TOL " k " G-K(I) " sc " G-SCALE(I)
                       END-IF
                   END-IF
               END-PERFORM
           END-IF
           MOVE 0 TO G-COUNT
           .
       PARSE-ONE.
      *> The C library of the system reads the text, so that the value is
      *> the nearest double, as in the fixture file.
           MOVE LOW-VALUES TO BUF
           STRING FUNCTION TRIM(TOK) DELIMITED BY SIZE X"00"
               DELIMITED BY SIZE INTO BUF
           MOVE 0 TO PV
           CALL "sscanf" USING BY REFERENCE BUF FMT PV
           .
       PARSE-ARGS.
           MOVE 0 TO NARGS
           MOVE 1 TO PTR
           PERFORM UNTIL PTR > 5000 OR G-ARGS(PTR:1) = SPACE
               OR NARGS >= 128
               MOVE SPACES TO TOK
               UNSTRING G-ARGS DELIMITED BY "," INTO TOK
                   WITH POINTER PTR
               END-UNSTRING
               ADD 1 TO NARGS
               PERFORM PARSE-ONE
               MOVE PV TO ARG(NARGS)
               MOVE ARG(NARGS) TO ARG-F32(NARGS)
               MOVE ARG(NARGS) TO FARR(NARGS)
           END-PERFORM
           .
       CALL-F64.
           EVALUATE FUNCTION TRIM(G-FUNC)
           WHEN "harmonic_response"
               CALL "rm_dynamics_harmonic_response" USING BY VALUE
                   ARG(1) ARG(2) BY REFERENCE OUT-T RM-DETAIL
                   RETURNING ST
           WHEN "resonance_peak"
               CALL "rm_dynamics_resonance_peak" USING BY VALUE ARG(1)
                   BY REFERENCE OUT-T RM-DETAIL RETURNING ST
           WHEN "zeta_from_decay"
               MOVE ARG(3) TO CYC
               CALL "rm_dynamics_zeta_from_decay" USING BY VALUE
                   ARG(1) ARG(2) CYC BY REFERENCE OUT-T RM-DETAIL
                   RETURNING ST
           WHEN "zeta_from_half_power"
               CALL "rm_dynamics_zeta_from_half_power" USING BY VALUE
                   ARG(1) ARG(2) BY REFERENCE OUT-T RM-DETAIL
                   RETURNING ST
           WHEN "cqc_correlation"
               CALL "rm_dynamics_cqc_correlation" USING BY VALUE
                   ARG(1) ARG(2) BY REFERENCE OUT-T RM-DETAIL
                   RETURNING ST
           WHEN "rayleigh_coefficients"
               CALL "rm_dynamics_rayleigh_coefficients" USING BY VALUE
                   ARG(1) ARG(2) ARG(3) ARG(4) BY REFERENCE OUT-T
                   RM-DETAIL RETURNING ST
           WHEN "rayleigh_ratio"
               CALL "rm_dynamics_rayleigh_ratio" USING BY VALUE
                   ARG(1) ARG(2) ARG(3) BY REFERENCE OUT-T RM-DETAIL
                   RETURNING ST
           WHEN "free_response"
               PERFORM MAKE-SDOF-64
               IF ST = 0
                   CALL "rm_dynamics_free_response" USING BY REFERENCE
                       RM-SDOF BY VALUE ARG(3) ARG(4) ARG(5)
                       BY REFERENCE OUT-T RM-DETAIL RETURNING ST
               END-IF
           WHEN "step_response"
               PERFORM MAKE-SDOF-64
               IF ST = 0
                   CALL "rm_dynamics_step_response" USING BY REFERENCE
                       RM-SDOF BY VALUE ARG(3) BY REFERENCE OUT-T
                       RM-DETAIL RETURNING ST
               END-IF
           WHEN "rectangular_pulse_response"
               PERFORM MAKE-SDOF-64
               IF ST = 0
                   CALL "rm_dynamics_rectangular_pulse_response"
                       USING BY REFERENCE RM-SDOF BY VALUE ARG(3)
                       ARG(4) BY REFERENCE OUT-T RM-DETAIL
                       RETURNING ST
               END-IF
           WHEN "ramp_step_response"
               PERFORM MAKE-SDOF-64
               IF ST = 0
                   CALL "rm_dynamics_ramp_step_response" USING
                       BY REFERENCE RM-SDOF BY VALUE ARG(3) ARG(4)
                       BY REFERENCE OUT-T RM-DETAIL RETURNING ST
               END-IF
           WHEN "srss"
               MOVE NARGS TO N8
               CALL "rm_dynamics_srss" USING BY REFERENCE ARG(1)
                   BY VALUE N8 BY REFERENCE OUT-T RM-DETAIL
                   RETURNING ST
           WHEN "cqc"
               MOVE ARG(2) TO N8
               COMPUTE IX2 = 3 + N8
               CALL "rm_dynamics_cqc" USING BY REFERENCE ARG(3)
                   BY VALUE N8 BY REFERENCE ARG(IX2) BY VALUE N8
                   ARG(1) BY REFERENCE OUT-T RM-DETAIL RETURNING ST
           WHEN "participation"
               MOVE ARG(1) TO N8
               COMPUTE IX1 = 2 + N8 * N8
               COMPUTE IX2 = IX1 + N8
               CALL "rm_dynamics_participation" USING BY REFERENCE
                   ARG(2) BY VALUE N8 BY REFERENCE ARG(IX1) ARG(IX2)
                   OUT-T RM-DETAIL RETURNING ST
           WHEN OTHER
               MOVE 1 TO WS-SKIPPED
           END-EVALUATE
           .
       MAKE-SDOF-64.
           CALL "rm_dynamics_sdof_new" USING BY VALUE ARG(1) ARG(2)
               BY REFERENCE RM-SDOF RM-DETAIL RETURNING ST
           .
       MAKE-SDOF-32.
           CALL "rm_dynamics_sdof_new_f32" USING BY VALUE ARG-D32(1)
               ARG-D32(2) BY REFERENCE RM-SDOF-F32 RM-DETAIL
               RETURNING ST
           .
       CALL-F32.
           EVALUATE FUNCTION TRIM(G-FUNC)
           WHEN "harmonic_response"
               CALL "rm_dynamics_harmonic_response_f32" USING BY VALUE
                   ARG-D32(1) ARG-D32(2) BY REFERENCE OUT32-T RM-DETAIL
                   RETURNING ST
           WHEN "resonance_peak"
               CALL "rm_dynamics_resonance_peak_f32" USING BY VALUE
                   ARG-D32(1) BY REFERENCE OUT32-T RM-DETAIL
                   RETURNING ST
           WHEN "zeta_from_decay"
               MOVE ARG(3) TO CYC
               CALL "rm_dynamics_zeta_from_decay_f32" USING BY VALUE
                   ARG-D32(1) ARG-D32(2) CYC BY REFERENCE OUT32-T
                   RM-DETAIL RETURNING ST
           WHEN "zeta_from_half_power"
               CALL "rm_dynamics_zeta_from_half_power_f32" USING
                   BY VALUE ARG-D32(1) ARG-D32(2) BY REFERENCE OUT32-T
                   RM-DETAIL RETURNING ST
           WHEN "cqc_correlation"
               CALL "rm_dynamics_cqc_correlation_f32" USING BY VALUE
                   ARG-D32(1) ARG-D32(2) BY REFERENCE OUT32-T RM-DETAIL
                   RETURNING ST
           WHEN "rayleigh_coefficients"
               CALL "rm_dynamics_rayleigh_coefficients_f32" USING
                   BY VALUE ARG-D32(1) ARG-D32(2) ARG-D32(3) ARG-D32(4)
                   BY REFERENCE OUT32-T RM-DETAIL RETURNING ST
           WHEN "rayleigh_ratio"
               CALL "rm_dynamics_rayleigh_ratio_f32" USING BY VALUE
                   ARG-D32(1) ARG-D32(2) ARG-D32(3) BY REFERENCE
                   OUT32-T RM-DETAIL RETURNING ST
           WHEN "free_response"
               PERFORM MAKE-SDOF-32
               IF ST = 0
                   CALL "rm_dynamics_free_response_f32" USING
                       BY REFERENCE RM-SDOF-F32 BY VALUE ARG-D32(3)
                       ARG-D32(4) ARG-D32(5) BY REFERENCE OUT32-T
                       RM-DETAIL RETURNING ST
               END-IF
           WHEN "step_response"
               PERFORM MAKE-SDOF-32
               IF ST = 0
                   CALL "rm_dynamics_step_response_f32" USING
                       BY REFERENCE RM-SDOF-F32 BY VALUE ARG-D32(3)
                       BY REFERENCE OUT32-T RM-DETAIL RETURNING ST
               END-IF
           WHEN "rectangular_pulse_response"
               PERFORM MAKE-SDOF-32
               IF ST = 0
                   CALL "rm_dynamics_rectangular_pulse_response_f32"
                       USING BY REFERENCE RM-SDOF-F32 BY VALUE
                       ARG-D32(3) ARG-D32(4) BY REFERENCE OUT32-T
                       RM-DETAIL RETURNING ST
               END-IF
           WHEN "ramp_step_response"
               PERFORM MAKE-SDOF-32
               IF ST = 0
                   CALL "rm_dynamics_ramp_step_response_f32" USING
                       BY REFERENCE RM-SDOF-F32 BY VALUE ARG-D32(3)
                       ARG-D32(4) BY REFERENCE OUT32-T RM-DETAIL
                       RETURNING ST
               END-IF
           WHEN "srss"
               MOVE NARGS TO N8
               CALL "rm_dynamics_srss_f32" USING BY REFERENCE FARR(1)
                   BY VALUE N8 BY REFERENCE OUT32-T RM-DETAIL
                   RETURNING ST
           WHEN "cqc"
               MOVE ARG(2) TO N8
               COMPUTE IX2 = 3 + N8
               CALL "rm_dynamics_cqc_f32" USING BY REFERENCE FARR(3)
                   BY VALUE N8 BY REFERENCE FARR(IX2) BY VALUE N8
                   ARG-D32(1) BY REFERENCE OUT32-T RM-DETAIL
                   RETURNING ST
           WHEN "participation"
               MOVE ARG(1) TO N8
               COMPUTE IX1 = 2 + N8 * N8
               COMPUTE IX2 = IX1 + N8
               CALL "rm_dynamics_participation_f32" USING BY REFERENCE
                   FARR(2) BY VALUE N8 BY REFERENCE FARR(IX1)
                   FARR(IX2) OUT32-T RM-DETAIL RETURNING ST
           WHEN OTHER
               MOVE 1 TO WS-SKIPPED
           END-EVALUATE
           .
