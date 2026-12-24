*> The small structs of the header for double (COMP-2): Langaus64, Limits64, Pair64,
*> Quad64 and Inverted64. HSTYPES32 holds the float (COMP-1) forms.
*> Pass an item of this copybook BY REFERENCE where a function takes a struct.
01 HS-LANGAUS.
   05 HS-LANGAUS-LOCATION      COMP-2.
   05 HS-LANGAUS-WIDTH         COMP-2.
   05 HS-LANGAUS-SIGMA         COMP-2.
*> The same layout, for the std_dev argument of the _u functions.
01 HS-LANGAUS-STD.
   05 HS-LANGAUS-STD-LOCATION  COMP-2.
   05 HS-LANGAUS-STD-WIDTH     COMP-2.
   05 HS-LANGAUS-STD-SIGMA     COMP-2.
01 HS-LIMITS.
   05 HS-LIMITS-TOLERANCE      COMP-2.
   05 HS-LIMITS-T-MAX          COMP-2.
   05 HS-LIMITS-MAX-PANELS     BINARY-DOUBLE UNSIGNED.
01 HS-PAIR.
   05 HS-PAIR-FIRST            COMP-2.
   05 HS-PAIR-SECOND           COMP-2.
01 HS-QUAD.
   05 HS-QUAD-VALUE-FIRST      COMP-2.
   05 HS-QUAD-VALUE-SECOND     COMP-2.
   05 HS-QUAD-STD-FIRST        COMP-2.
   05 HS-QUAD-STD-SECOND       COMP-2.
01 HS-INVERTED.
   05 HS-INVERTED-VALUE        COMP-2.
   05 HS-INVERTED-ERROR        COMP-2.
