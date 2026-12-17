      *> struct rm_dynamics_error_detail (168 bytes).
       01 RM-DETAIL.
          05 RM-DETAIL-CODE            PIC S9(9) COMP-5.
          05 RM-DETAIL-SET             PIC 9(9) COMP-5.
          05 RM-DETAIL-EXPECTED        USAGE BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-FOUND           USAGE BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-INDEX           USAGE BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-EXPECTED-VALUE  USAGE COMP-2.
          05 RM-DETAIL-FOUND-VALUE     USAGE COMP-2.
          05 RM-DETAIL-FIELD           PIC X(32).
          05 RM-DETAIL-REASON          PIC X(128).
