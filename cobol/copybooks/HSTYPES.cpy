      * The small structs of the header: Langaus, Limits, Pair, Quad and Inverted.
      * Use COPY HSTYPES REPLACING LEADING ==:P:== BY ==prefix-==
      *                            ==:USE:== BY ==COMP-2==.
      * COMP-2 is double (Langaus64 and the rest). COMP-1 is float (the 32 forms).
      * Pass an item of this copybook BY REFERENCE where a function takes a struct.
       01 :P:LANGAUS.
          05 :P:LANGAUS-LOCATION      USAGE :USE:.
          05 :P:LANGAUS-WIDTH         USAGE :USE:.
          05 :P:LANGAUS-SIGMA         USAGE :USE:.
       01 :P:LIMITS.
          05 :P:LIMITS-TOLERANCE      USAGE :USE:.
          05 :P:LIMITS-T-MAX          USAGE :USE:.
          05 FILLER                   PIC X(0).
          05 :P:LIMITS-MAX-PANELS     BINARY-DOUBLE UNSIGNED.
       01 :P:PAIR.
          05 :P:PAIR-FIRST            USAGE :USE:.
          05 :P:PAIR-SECOND           USAGE :USE:.
       01 :P:QUAD.
          05 :P:QUAD-VALUE-FIRST      USAGE :USE:.
          05 :P:QUAD-VALUE-SECOND     USAGE :USE:.
          05 :P:QUAD-STD-FIRST        USAGE :USE:.
          05 :P:QUAD-STD-SECOND       USAGE :USE:.
       01 :P:INVERTED.
          05 :P:INVERTED-VALUE        USAGE :USE:.
          05 :P:INVERTED-ERROR        USAGE :USE:.
