      *> Replay of tests/data/uncertain_reference.tsv against the C library, through the
      *> _propagate calls of the RMUNCERT copybook. All inputs are exact (std_dev 0): the value, the
      *> gradient and a zero std_dev of each row are checked. A row whose function has no entry in
      *> RM-FUNCTIONS-U is a failure ("no uncertain form"). Usage: replay_u <file>
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAYU.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD CASES.
       01 CASE-LINE PIC X(2000).
       WORKING-STORAGE SECTION.
       COPY RMDETAIL.
       COPY RMUNCERT.
       01 WS-PATH      PIC X(512).
       01 WS-EOF       PIC 9 VALUE 0.
       01 F-FUNC       PIC X(40).
       01 F-IDX        PIC X(10).
       01 F-ARGS       PIC X(900).
       01 F-VAL        PIC X(80).
       01 F-GRAD       PIC X(900).
       01 TOK          PIC X(80).
       01 PTR          PIC 9(5).
       01 I            PIC 9(4).
       01 J            PIC 9(4).
       01 FN           PIC 9(4).
       01 OIDX         PIC 9(4).
       01 CYC          USAGE BINARY-LONG UNSIGNED VALUE 0.
       01 ST           PIC S9(9) COMP-5.
       01 WANT         USAGE COMP-2.
       01 DIFF         USAGE COMP-2.
       01 SCALE-V      USAGE COMP-2.
       01 N-ROWS       PIC 9(6) VALUE 0.
       01 N-FAIL       PIC 9(6) VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT WS-PATH FROM COMMAND-LINE
           OPEN INPUT CASES
           PERFORM UNTIL WS-EOF = 1
               READ CASES
                   AT END MOVE 1 TO WS-EOF
                   NOT AT END PERFORM ONE-LINE
               END-READ
           END-PERFORM
           CLOSE CASES
           DISPLAY "uncertain replay: " N-ROWS " rows, " N-FAIL " failures"
           IF N-FAIL > 0 OR N-ROWS = 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       ONE-LINE.
           IF CASE-LINE(1:1) = "#" OR CASE-LINE = SPACES
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F-FUNC F-IDX F-ARGS F-VAL F-GRAD
           UNSTRING CASE-LINE DELIMITED BY X"09"
               INTO F-FUNC F-IDX F-ARGS F-VAL F-GRAD
           ADD 1 TO N-ROWS
           MOVE 0 TO CYC
           IF F-FUNC = "zeta_from_decay_3"
               MOVE "zeta_from_decay" TO F-FUNC
               MOVE 3 TO CYC
           END-IF
           MOVE 1 TO FN
           PERFORM UNTIL FN > RM-FN-U-COUNT
                   OR RM-FN-U-NAME(FN) = F-FUNC
               ADD 1 TO FN
           END-PERFORM
           IF FN > RM-FN-U-COUNT
               DISPLAY "FAIL no uncertain form: " FUNCTION TRIM(F-FUNC)
               ADD 1 TO N-FAIL
               EXIT PARAGRAPH
           END-IF
           MOVE 1 TO PTR
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > RM-FN-U-NIN(FN)
               MOVE SPACES TO TOK
               UNSTRING F-ARGS DELIMITED BY "," OR SPACE
                   INTO TOK WITH POINTER PTR
               MOVE FUNCTION NUMVAL-F(TOK) TO RM-U-VALUE(J)
               MOVE 0 TO RM-U-STD(J)
           END-PERFORM
           MOVE FN TO RM-U-FN
           MOVE CYC TO RM-U-CYCLES
           PERFORM RM-CALL-U
           MOVE RM-U-STATUS TO ST
           IF ST NOT = 0
               DISPLAY "FAIL status " ST " " FUNCTION TRIM(F-FUNC)
               ADD 1 TO N-FAIL
               EXIT PARAGRAPH
           END-IF
           COMPUTE OIDX = FUNCTION NUMVAL(F-IDX) + 1
           MOVE FUNCTION NUMVAL-F(F-VAL) TO WANT
           MOVE RM-U-OUT-VALUE(OIDX) TO DIFF
           PERFORM CHECK
           IF RM-U-OUT-STD(OIDX) NOT = 0 OR RM-U-OUT-NOTE(OIDX) NOT = 0
               DISPLAY "FAIL std_dev or note " FUNCTION TRIM(F-FUNC)
               ADD 1 TO N-FAIL
           END-IF
           MOVE 1 TO PTR
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > RM-FN-U-NIN(FN)
               MOVE SPACES TO TOK
               UNSTRING F-GRAD DELIMITED BY "," OR SPACE
                   INTO TOK WITH POINTER PTR
               MOVE FUNCTION NUMVAL-F(TOK) TO WANT
               COMPUTE I = (OIDX - 1) * RM-FN-U-NIN(FN) + J
               MOVE RM-U-OUT-GRAD(I) TO DIFF
               PERFORM CHECK
           END-PERFORM.
      *> DIFF holds the got value, WANT the reference. Relative 1e-9, floor 1e-12.
       CHECK.
           MOVE FUNCTION ABS(WANT) TO SCALE-V
           IF SCALE-V < 1.0E-12
               MOVE 1.0E-12 TO SCALE-V
           END-IF
           COMPUTE DIFF = FUNCTION ABS(DIFF - WANT)
           IF DIFF > 1.0E-9 * SCALE-V
               DISPLAY "FAIL " FUNCTION TRIM(F-FUNC) " " F-IDX " got "
                   RM-U-OUT-VALUE(OIDX) " want " WANT
               ADD 1 TO N-FAIL
           END-IF.
       COPY RMUNCALL.
