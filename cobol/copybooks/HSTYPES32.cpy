*> The small structs of the header for float (COMP-1): Langaus32, Limits32, Pair32,
*> Quad32 and Inverted32. HSTYPES holds the double (COMP-2) forms.
*> Pass an item of this copybook BY REFERENCE where a function takes a struct.
01 HS32-LANGAUS.
   05 HS32-LANGAUS-LOCATION      COMP-1.
   05 HS32-LANGAUS-WIDTH         COMP-1.
   05 HS32-LANGAUS-SIGMA         COMP-1.
*> The same layout, for the std_dev argument of the _u functions.
01 HS32-LANGAUS-STD.
   05 HS32-LANGAUS-STD-LOCATION  COMP-1.
   05 HS32-LANGAUS-STD-WIDTH     COMP-1.
   05 HS32-LANGAUS-STD-SIGMA     COMP-1.
01 HS32-LIMITS.
   05 HS32-LIMITS-TOLERANCE      COMP-1.
   05 HS32-LIMITS-T-MAX          COMP-1.
   05 HS32-LIMITS-MAX-PANELS     BINARY-DOUBLE UNSIGNED.
01 HS32-PAIR.
   05 HS32-PAIR-FIRST            COMP-1.
   05 HS32-PAIR-SECOND           COMP-1.
01 HS32-QUAD.
   05 HS32-QUAD-VALUE-FIRST      COMP-1.
   05 HS32-QUAD-VALUE-SECOND     COMP-1.
   05 HS32-QUAD-STD-FIRST        COMP-1.
   05 HS32-QUAD-STD-SECOND       COMP-1.
01 HS32-INVERTED.
   05 HS32-INVERTED-VALUE        COMP-1.
   05 HS32-INVERTED-ERROR        COMP-1.
