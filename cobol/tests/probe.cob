       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMDETAIL.
       COPY RMSDOF.
       01 ST PIC S9(9) COMP-5.
       01 W  USAGE COMP-2 VALUE 6.283185307179586.
       01 Z  USAGE COMP-2 VALUE 0.05.
       01 PER USAGE COMP-2.
       01 FW.
          05 F  USAGE COMP-1 VALUE 2.5.
          05 FPAD PIC X(4) VALUE LOW-VALUE.
       01 FDW REDEFINES FW USAGE COMP-2.
       01 ORDER-N BINARY-DOUBLE UNSIGNED.
       01 WORK-N BINARY-DOUBLE UNSIGNED.
       01 VERSION-PTR USAGE POINTER.
       01 VERSION-TEXT BASED.
          05 VERSION-CHAR PIC X OCCURS 3.
       PROCEDURE DIVISION.
      *> Given workspace orders, when sized, then 2*n*(n+1) slots result.
           PERFORM VARYING ORDER-N FROM 0 BY 1 UNTIL ORDER-N > 8
               CALL "rm_dynamics_newmark_mdof_work_len"
                   USING BY VALUE ORDER-N RETURNING WORK-N
               IF WORK-N NOT = 2 * ORDER-N * (ORDER-N + 1)
                   MOVE 1 TO RETURN-CODE
                   GOBACK
               END-IF
           END-PERFORM
      *> Given the version export, when called, then a version string is returned.
           CALL "rm_dynamics_version" RETURNING VERSION-PTR
           IF VERSION-PTR = NULL
               MOVE 1 TO RETURN-CODE
               GOBACK
           END-IF
           SET ADDRESS OF VERSION-TEXT TO VERSION-PTR
           IF VERSION-CHAR(1) IS NOT NUMERIC OR VERSION-CHAR(2) NOT = "."
               OR VERSION-CHAR(3) IS NOT NUMERIC
               MOVE 1 TO RETURN-CODE
               GOBACK
           END-IF
           CALL "rm_dynamics_sdof_new" USING BY VALUE W Z
               BY REFERENCE RM-SDOF RM-DETAIL RETURNING ST
           DISPLAY ST " " RM-SDOF-OMEGA " " RM-SDOF-ZETA
           CALL "rm_dynamics_sdof_period" USING BY REFERENCE RM-SDOF
               PER RM-DETAIL RETURNING ST
           DISPLAY ST " " PER
           CALL "rm_dynamics_sdof_new_f32" USING BY VALUE FDW FDW
               BY REFERENCE RM-SDOF-F32 RM-DETAIL RETURNING ST
           DISPLAY ST " " RM-SDOF32-OMEGA
           STOP RUN.
