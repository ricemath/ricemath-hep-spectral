with Ada.Exceptions;
with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Hep_Spectral.Float_Ops;

package body Replay_Tests is
   use AUnit.Assertions;
   use Ricemath_Hep_Spectral;

   Values_Path : constant String := "tests/fixtures/values.tsv";
   --  The gate runs the tests from the root of the repository.

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Item : constant Fixture_Reader.Table := Fixture_Reader.Read (Values_Path);
   begin
      --  The counts are those of the Go reader (go/internal/fixture).
      Assert (Natural (Item.Rows.Length) = 78, "all rows");
      Assert (Fixture_Reader.Column (Item, "scale") = 4, "scale column");
      Assert (Fixture_Reader.Column (Item, "absent") = -1, "absent column");
      Assert (Fixture_Reader.Count (Item, "fox_wolfram") = 6, "fox_wolfram");
      Assert (Fixture_Reader.Count (Item, "smear") = 6, "smear");
      Assert (Fixture_Reader.Count (Item, "langaus") = 21, "langaus");
      Assert (Fixture_Reader.Count (Item, "compound_poisson") = 6, "compound_poisson");
      Assert
        (Fixture_Reader.Count (Item, "characteristic_inversion") = 16,
         "characteristic_inversion");
      Assert (Fixture_Reader.Count (Item, "wiener_deconvolve") = 2, "wiener_deconvolve");
      Assert (Fixture_Reader.Count (Item, "optimal_filter") = 3, "optimal_filter");
      Assert (Fixture_Reader.Count (Item, "jet_image_filter") = 2, "jet_image_filter");
      Assert (Fixture_Reader.Count (Item, "transverse_momentum") = 8, "transverse_momentum");
      Assert (Fixture_Reader.Count (Item, "beam_tune") = 8, "beam_tune");
      Assert (Fixture_Reader.Count (Item, "none") = 0, "unknown function");
   end Test_Row_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Text   : constant String :=
        "# comment" & ASCII.LF & "a" & ASCII.HT & "b" & ASCII.LF & ASCII.LF
        & "1" & ASCII.HT & "2" & ASCII.CR & ASCII.LF
        & "3" & ASCII.LF;
      Failed : Boolean := False;
   begin
      begin
         declare
            Item : constant Fixture_Reader.Table := Fixture_Reader.Parse ("x.tsv", Text);
         begin
            Assert (Natural (Item.Rows.Length) = 1, "not reached");
         end;
      exception
         when E : Fixture_Reader.Fixture_Error =>
            Failed := True;
            Assert
              (Ada.Exceptions.Exception_Message (E) = "x.tsv line 5: 1 fields, expected 2",
               "the message names the line");
      end;
      Assert (Failed, "a bad row raises an error");
      declare
         Good : constant Fixture_Reader.Table :=
           Fixture_Reader.Parse ("y", "a" & ASCII.HT & "b" & ASCII.LF & "1" & ASCII.HT & ASCII.LF);
      begin
         Assert (Good.Rows (0).Fields (1) = "", "an empty field is kept");
         Assert (Good.Rows (0).Line = 2, "the line number");
      end;
   end Test_Bad_Row;

   procedure Test_Parse_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Failed : Boolean := False;
   begin
      Assert (Fixture_Reader.Parse_Float ("-1.5e2") = -150.0, "exponent");
      Assert (Fixture_Reader.Parse_Float ("1e-3") = 1.0E-3, "exponent without point");
      begin
         Assert (Fixture_Reader.Parse_Float ("nan") = 0.0, "not reached");
      exception
         when Fixture_Reader.Fixture_Error =>
            Failed := True;
      end;
      Assert (Failed, "nan is refused");
   end Test_Parse_Float;

   generic
      type Real is digits <>;
   procedure Check_Replay;

   procedure Check_Replay is
      package R is new Replay (Real);
      Worst : Long_Float := 0.0;
      Bound : constant Long_Float := R.Limit (256.0, "1.0");
   begin
      Assert (Bound = 256.0 * Long_Float (Real'Epsilon), "limit");
      Assert (R.Within (1.0, 1.0 + Bound, Bound), "within");
      Assert (not R.Within (1.0, 1.0 + 2.0 * Bound, Bound), "outside");
      Assert (R.Compare ((1.0, 2.0), "1.0,,2.0", 0.0, Worst), "list with an empty item");
      Assert (not R.Compare ((1.0, 2.5), "1.0,2.0", 0.1, Worst), "wrong value fails");
      Assert (not R.Compare ((1.0, 2.0), "1.0", 0.1, Worst), "count differs");
      Assert (Worst = 0.0, "worst");
      Assert
        (R.Kind_Matches ("invalid_input", Invalid_Input_Error ("alpha", "bad")),
         "kind before the colon");
      Assert
        (R.Kind_Matches ("invalid_input:alpha", Invalid_Input_Error ("alpha", "bad")),
         "whole kind");
      Assert (R.Kind_Matches ("overflow", Overflow_Error ("f")), "overflow");
      Assert (not R.Kind_Matches ("length", Overflow_Error ("f")), "other kind");
      Assert (R.Kind_Text (Length_Error ("out", 1, 2)) = "length:out", "length kind");
      Assert (R.Whole ("1", "", "2", "1.0"), "whole row");
      Assert (not R.Whole ("", "", "2", "1.0"), "no argument");
      Assert (not R.Whole ("1", "e", "2", "1.0"), "error and value");
      Assert (not R.Whole ("1", "", "2", "1;2"), "scale with semicolon");
   end Check_Replay;

   procedure Check_Replay_Float is new Check_Replay (Float);
   procedure Check_Replay_Long is new Check_Replay (Long_Float);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Replay_Float;
      Check_Replay_Long;
   end Test_Replay;

   generic
      type Real is digits <>;
   procedure Check_Helpers;

   procedure Check_Helpers is
      package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);
      package R is new Replay (Real);

      function Near (Got : Real; Want : Long_Float) return Boolean is
        (R.Within (Ops.To_F64 (Got), Want, R.Limit (256.0, "1.0") * Long_Float'Max (1.0, abs Want)));

      One  : constant Real := Ops.From_F64 (1.0);
      Pair : constant Ops.Pair := Ops.Sin_Cos (One);
   begin
      Assert (Ops.Epsilon = Real'Epsilon, "epsilon");
      Assert (Ops.Round (2.5) = 3.0 and Ops.Round (-2.5) = -3.0, "round ties away from 0");
      Assert (Ops.Round (2.4) = 2.0, "round down");
      Assert (Ops.Sqrt (4.0) = 2.0, "sqrt");
      Assert (Ops.Ln (1.0) = 0.0 and Ops.Exp (0.0) = 1.0 and Ops.Cos (0.0) = 1.0, "at 0 and 1");
      Assert (Ops.Atan2 (0.0, 1.0) = 0.0 and Ops.Atan2 (0.0, 0.0) = 0.0, "atan2 at 0");
      Assert (Near (Ops.Exp (One), 2.718281828459045), "exp 1");
      Assert (Near (Ops.Ln (2.0), 0.6931471805599453), "ln 2");
      Assert (Near (Ops.Cos (One), 0.5403023058681398), "cos 1");
      Assert (Near (Pair.Sin, 0.8414709848078965) and Near (Pair.Cos, 0.5403023058681398), "sin_cos 1");
      Assert (Near (Ops.Atan2 (1.0, 1.0), 0.7853981633974483), "atan2 1 1");
      Assert (Near (Ops.Atan2 (1.0, -1.0), 2.356194490192345), "atan2 in the second quadrant");
      Assert (Near (Ops.Hypot (3.0, 4.0), 5.0), "hypot");
      Assert (Near (Ops.Hypot (3.0E30, -4.0E30) / 1.0E30, 5.0), "hypot without overflow");
      Assert (Ops.Is_Finite (One) and Ops.Is_Finite (Real'Last), "finite");
      Assert (Ops.From_F64 (0.1) = Real (0.1), "from_f64");
   end Check_Helpers;

   procedure Check_Helpers_Float is new Check_Helpers (Float);
   procedure Check_Helpers_Long is new Check_Helpers (Long_Float);

   procedure Test_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Helpers_Float;
      Check_Helpers_Long;
   end Test_Helpers;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Row_Counts'Access, "row counts equal the Go reader");
      Register_Routine (T, Test_Bad_Row'Access, "a bad row names the line");
      Register_Routine (T, Test_Parse_Float'Access, "float text");
      Register_Routine (T, Test_Replay'Access, "replay comparison rules");
      Register_Routine (T, Test_Helpers'Access, "float helpers agree with Go within tolerance");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Replay");
   end Name;
end Replay_Tests;
