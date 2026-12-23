--  The replay helper: the comparison rules of the Rust replay
--  (tests/common/mod.rs) and of go/replay_test.go. The limit of a row is
--  factor * epsilon * scale, with the epsilon of Real.

with Ricemath_Hep_Spectral;

generic
   type Real is digits <>;
package Replay is
   type Value_List is array (Positive range <>) of Long_Float;

   function Limit (Factor : Long_Float; Scale : String) return Long_Float;
   --  Raises Fixture_Reader.Fixture_Error when Scale is not a number.

   function Within (Got, Want, Bound : Long_Float) return Boolean;
   --  True when |Got - Want| <= Bound. A NaN gives False.

   function Kind_Text (Item : Ricemath_Hep_Spectral.Error_Value) return String;
   --  "invalid_input:name", "length:name", "overflow", "write", or "".

   function Kind_Matches
     (Want : String; Item : Ricemath_Hep_Spectral.Error_Value) return Boolean;
   --  Want is the kind of a fixture row, or its part before ':'.

   function Compare
     (Got : Value_List; Want : String; Bound : Long_Float; Worst : in out Long_Float)
      return Boolean;
   --  Want is a list with commas. An empty item is skipped. Worst keeps the
   --  largest difference of the values that pass.

   function Whole
     (Args, Error, Value, Scale : String) return Boolean;
   --  The row rule of the Rust loader: it has an argument, it has not both an
   --  error and a value, and the scale has no ';'.
end Replay;
