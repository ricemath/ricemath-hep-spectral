      * The struct Detail of the header. Pass it as the last argument, BY REFERENCE.
      * After an error, HS-KIND is the status and the text fields name the argument
      * and the rule. The text is padded with zero bytes. FILLER keeps the C alignment.
       01 HS-DETAIL.
          05 HS-KIND                  BINARY-LONG.
          05 HS-NAME                  PIC X(64).
          05 HS-REASON                PIC X(192).
          05 FILLER                   PIC X(4).
          05 HS-NAME-LEN              BINARY-DOUBLE UNSIGNED.
          05 HS-REASON-LEN            BINARY-DOUBLE UNSIGNED.
