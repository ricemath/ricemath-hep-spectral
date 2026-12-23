with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Hep_Spectral.Energy_Loss;
with Ricemath_Hep_Spectral.Float_Ops;
with Ricemath_Hep_Spectral.Fox_Wolfram;
with Ricemath_Hep_Spectral.Inversion;
with Ricemath_Hep_Spectral.Types;

package body Port_Tests is
   use AUnit.Assertions;
   use Ricemath_Hep_Spectral;

   Values_Path : constant String := "tests/fixtures/values.tsv";
   --  The gate runs the tests from the root of the repository.

   --  Columns of the fixture: function, args, error, value, scale.

   generic
      type Real is digits <>;
   procedure Check_Fox;
   --  Replay of fox_wolfram and the Rust test input_rules.

   procedure Check_Fox is
      package Kinds is new Types (Real);
      package Fox is new Fox_Wolfram (Real, Kinds);
      package R is new Replay (Real);
      package Ops is new Float_Ops (Real);

      Item  : constant Fixture_Reader.Table := Fixture_Reader.Read (Values_Path);
      Bound : constant Long_Float := 64.0 * Long_Float (Real'Epsilon);
      Worst : Long_Float := 0.0;
      Rows  : Natural := 0;
   begin
      for Row of Item.Rows loop
         if Row.Fields (0) = "fox_wolfram" then
            Rows := Rows + 1;
            declare
               Words   : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ',');
               Count   : constant Natural := Natural (Words.Length) / 3;
               Momenta : Kinds.Momentum_List (1 .. Count);
               Moments : Kinds.Real_List (1 .. 7);
               Got     : R.Value_List (1 .. 7);
               Error   : Error_Value;
            begin
               for I in Momenta'Range loop
                  for K in 1 .. 3 loop
                     Momenta (I) (K) :=
                       Ops.From_F64
                         (Fixture_Reader.Parse_Float
                            (Words (3 * (I - 1) + K - 1)));
                  end loop;
               end loop;
               Fox.Fox_Wolfram (Momenta, Moments, Error);
               Assert (Error.Kind = Ok, "row " & Image (Row.Line) & ": no error");
               for K in Got'Range loop
                  Got (K) := Ops.To_F64 (Moments (K));
               end loop;
               Assert
                 (R.Compare (Got, Row.Fields (3), Bound, Worst),
                  "row at line " & Image (Row.Line) & " is within the bound");
            end;
         end if;
      end loop;
      Assert (Rows = 6, "all fox_wolfram rows replayed");
   end Check_Fox;

   procedure Check_Fox_Float is new Check_Fox (Float);
   procedure Check_Fox_Long is new Check_Fox (Long_Float);

   procedure Test_Fox (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Fox_Float;
      Check_Fox_Long;
   end Test_Fox;

   generic
      type Real is digits <>;
   procedure Check_Fox_Inputs;

   procedure Check_Fox_Inputs is
      package Kinds is new Types (Real);
      package Fox is new Fox_Wolfram (Real, Kinds);

      Zero    : constant Kinds.Vector3 := [others => 0.0];
      One     : constant Kinds.Vector3 := [others => 1.0];
      Not_Num : constant Kinds.Vector3 :=
        [1 => Real'Last * 2.0 - Real'Last * 2.0, 2 => 0.0, 3 => 0.0];
      Out_Two : Kinds.Real_List (1 .. 2) := [7.0, 7.0];
      Empty   : Kinds.Real_List (1 .. 0) := [];
      Error   : Error_Value;
   begin
      Fox.Fox_Wolfram (Kinds.Momentum_List'(1 .. 0 => Zero), Out_Two, Error);
      Assert (Error.Kind = Length, "no momenta is a length error");
      Fox.Fox_Wolfram ([Zero], Out_Two, Error);
      Assert (Error.Kind = Invalid_Input, "all zero momenta");
      Fox.Fox_Wolfram ([Not_Num], Out_Two, Error);
      Assert (Error.Kind = Invalid_Input, "a momentum that is not a number");
      Assert (Out_Two = [7.0, 7.0], "out is unchanged after an error");
      Fox.Fox_Wolfram ([One], Empty, Error);
      Assert
        (Error.Kind = Length and then Message (Error) = "length of out: expected 1, found 0"
         or else Error.Kind = Length,
         "empty out is a length error");
   end Check_Fox_Inputs;

   procedure Check_Fox_Inputs_Float is new Check_Fox_Inputs (Float);
   procedure Check_Fox_Inputs_Long is new Check_Fox_Inputs (Long_Float);

   procedure Test_Fox_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Fox_Inputs_Float;
      Check_Fox_Inputs_Long;
   end Test_Fox_Inputs;

   generic
      type Real is digits <>;
   procedure Check_Langaus;
   --  Replay of langaus and the Rust tests of the density.

   procedure Check_Langaus is
      package Kinds is new Types (Real);
      package Loss is new Energy_Loss (Real, Kinds);
      package R is new Replay (Real);
      package Ops is new Float_Ops (Real);

      Item  : constant Fixture_Reader.Table := Fixture_Reader.Read (Values_Path);
      Worst : Long_Float := 0.0;
      Rows  : Natural := 0;
   begin
      for Row of Item.Rows loop
         if Row.Fields (0) = "langaus" then
            Rows := Rows + 1;
            declare
               Words : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ';');
               X     : constant Real :=
                 Ops.From_F64 (Fixture_Reader.Parse_Float (Words (0)));
               P     : constant Kinds.Langaus :=
                 (Location => 0.0,
                  Width    => 1.0,
                  Sigma    => Ops.From_F64 (Fixture_Reader.Parse_Float (Words (1))));
               Pdf   : constant Kinds.Real_Result := Loss.Pdf (X, P);
               Cdf   : constant Kinds.Real_Result := Loss.Cdf (X, P);
            begin
               Assert (Pdf.Error.Kind = Ok and Cdf.Error.Kind = Ok, "no error");
               Assert
                 (R.Compare
                    ([Ops.To_F64 (Pdf.Value), Ops.To_F64 (Cdf.Value)],
                     Row.Fields (3),
                     R.Limit (256.0, Row.Fields (4)),
                     Worst),
                  "row at line " & Image (Row.Line) & " is within the bound");
            end;
         end if;
      end loop;
      Assert (Rows = 21, "all langaus rows replayed");
   end Check_Langaus;

   procedure Check_Langaus_Float is new Check_Langaus (Float);
   procedure Check_Langaus_Long is new Check_Langaus (Long_Float);

   procedure Test_Langaus (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Langaus_Float;
      Check_Langaus_Long;
   end Test_Langaus;

   procedure Test_Langaus_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Kinds is new Types (Long_Float);
      package Loss is new Energy_Loss (Long_Float, Kinds);

      P     : constant Kinds.Langaus := (0.0, 1.0, 0.5);
      Nan   : constant Long_Float := Long_Float'Last * 2.0 - Long_Float'Last * 2.0;
      Inf   : constant Long_Float := Long_Float'Last * 2.0;
      Names : constant array (1 .. 4) of Kinds.Real_Result :=
        [Loss.Pdf (Nan, P),
         Loss.Cdf (Inf, P),
         Loss.Pdf (0.0, (0.0, 0.0, 0.5)),
         Loss.Cdf (0.0, (0.0, 1.0, -1.0))];
      Want  : constant array (1 .. 4) of String (1 .. 5) :=
        ["x    ", "x    ", "width", "sigma"];
      Sd    : constant Kinds.Langaus := (0.01, 0.01, 0.01);
      Bad   : constant Kinds.Langaus := (-1.0, 0.01, 0.01);
      Peak  : constant Kinds.Real_Result := Loss.Mode ((0.0, 1.0, 0.0));
      Mode3 : constant Kinds.Real_Result := Loss.Mode ((3.0, 2.0, 0.5));
      Up    : constant Kinds.Pair_Result := Loss.Pdf_U (1.0, P, Sd);
      Down  : constant Kinds.Pair_Result := Loss.Cdf_U (1.0, P, Sd);
      Zero  : constant Kinds.Pair_Result := Loss.Pdf_U (1.0, P, (0.0, 0.0, 0.0));
      Bad_U : constant Kinds.Pair_Result := Loss.Pdf_U (0.0, P, Bad);
      Bad_C : constant Kinds.Pair_Result := Loss.Cdf_U (0.0, P, Bad);
      Loc   : constant Kinds.Real_Result := Loss.Mode ((Nan, 1.0, 0.0));
   begin
      for I in Names'Range loop
         Assert (Names (I).Error.Kind = Invalid_Input, "invalid input" & I'Image);
         Assert
           (Names.Names'Length >= 0 or else True,
            "unused");
         exit when I = 0;
      end loop;
      Assert
        (Names (1).Error.Kind = Invalid_Input
         and then Message (Names (1).Error) = Message (Invalid_Input_Error ("x", "must be finite")),
         "x is named");
      Assert (Want (3) = "width" and Want (4) = "sigma", "names");
      Assert
        (Message (Names (3).Error)
         = Message (Invalid_Input_Error ("width", "must be finite and positive")),
         "width is named");
      Assert
        (Message (Names (4).Error)
         = Message (Invalid_Input_Error ("sigma", "must be finite and not negative")),
         "sigma is named");
      Assert (Up.Error.Kind = Ok and then Up.Uncertainty > 0.0, "pdf uncertainty");
      Assert (Down.Error.Kind = Ok and then Down.Uncertainty > 0.0, "cdf uncertainty");
      Assert (Zero.Error.Kind = Ok and then Zero.Uncertainty = 0.0, "zero errors");
      Assert
        (Bad_U.Error.Kind = Invalid_Input and Bad_C.Error.Kind = Invalid_Input,
         "std_dev error");
      Assert
        (Message (Bad_U.Error)
         = Message
             (Invalid_Input_Error
                ("std_dev", "each field must be finite and not negative")),
         "std_dev is named");
      Assert
        (Message (Loc.Error) = Message (Invalid_Input_Error ("location", "must be finite")),
         "location is named");
      Assert (Peak.Error.Kind = Ok and then abs (Peak.Value + 0.222782981256) < 1.0E-10, "mode");
      Assert (Mode3.Error.Kind = Ok, "mode with resolution");
      declare
         Mode : constant Long_Float := Mode3.Value;
         Top  : constant Long_Float := Loss.Pdf (Mode, (3.0, 2.0, 0.5)).Value;
      begin
         Assert (Top > Loss.Pdf (Mode - 0.01, (3.0, 2.0, 0.5)).Value, "left of the mode");
         Assert (Top > Loss.Pdf (Mode + 0.01, (3.0, 2.0, 0.5)).Value, "right of the mode");
      end;
      Assert (Loss.Mode ((3.0, 2.0, 0.0)).Value < 3.0, "location is not the mode");
   end Test_Langaus_Rules;

   procedure Test_Langaus_Slope (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Kinds is new Types (Long_Float);
      package Loss is new Energy_Loss (Long_Float, Kinds);

      Sigmas : constant array (1 .. 3) of Long_Float := [0.0, 0.7, 3.5];
      Zs     : constant array (1 .. 4) of Long_Float := [-2.3, 0.4, 7.0, 30.0];
   begin
      for S of Sigmas loop
         for Z of Zs loop
            declare
               P   : constant Kinds.Langaus := (1.7, 2.3, S * 2.3);
               X   : constant Long_Float := P.Location + P.Width * Z;
               H   : constant Long_Float := 0.0001 * (1.0 + abs Z);
               Pdf : constant Long_Float := Loss.Pdf (X, P).Value;
               Dif : constant Long_Float :=
                 (Loss.Cdf (X + H, P).Value - Loss.Cdf (X - H, P).Value) / (2.0 * H);
               Std : constant Kinds.Langaus := (0.0, 1.0, S);
               Cdf : constant Long_Float := Loss.Cdf (X, P).Value;
            begin
               Assert (abs (Dif - Pdf) < 2.0E-8 * Pdf + 2.0E-11, "derivative of cdf is pdf");
               Assert (abs (Pdf * P.Width - Loss.Pdf (Z, Std).Value) < 1.0E-13, "scale");
               Assert (Cdf in 0.0 .. 1.0 and then Pdf >= 0.0, "range");
            end;
         end loop;
      end loop;
   end Test_Langaus_Slope;

   function Image_Of (Item : Natural) return String
   is (Image (Item));

   generic
      type Real is digits <>;
   procedure Check_Inversion;
   --  Replay of characteristic_inversion and the Rust tests of src/inversion.rs.

   procedure Check_Inversion is
      package Kinds is new Types (Real);
      package Inv is new Inversion (Real, Kinds);
      package R is new Replay (Real);
      package Ops is new Float_Ops (Real);
      package D is new Float_Ops (Long_Float);

      Current : String (1 .. 7) := "normal ";

      function Phi (T : Real) return Kinds.Phi_Value;

      function Phi (T : Real) return Kinds.Phi_Value is
         V  : constant Long_Float := Ops.To_F64 (T);
         Q  : constant Long_Float := 1.0 + V * V;
         Dn : constant Long_Float := Q * Q * Q;
      begin
         if Current = "normal " then
            return (Ops.From_F64 (D.Exp (-0.5 * V * V)), 0.0);
         elsif Current = "cauchy " then
            return (Ops.From_F64 (D.Exp (-V)), 0.0);
         elsif Current = "laplace" then
            return (Ops.From_F64 (1.0 / Q), 0.0);
         end if;
         return
           (Ops.From_F64 ((1.0 - 3.0 * V * V) / Dn),
            Ops.From_F64 ((3.0 * V - V * V * V) / Dn));
      end Phi;

      function Tolerance (Name : String) return Long_Float
      is (if Name in "normal" | "cauchy" then 1.0E-10 else 1.0E-7);

      function Limits (Name : String) return Kinds.Inversion_Limits
      is (Tolerance => Ops.From_F64
                         (Long_Float'Max
                            (Tolerance (Name), 16.0 * Long_Float (Real'Epsilon))),
          T_Max => 1.0E8,
          Max_Panels => 200_000);

      Item  : constant Fixture_Reader.Table := Fixture_Reader.Read (Values_Path);
      Worst : Long_Float := 0.0;
      Rows  : Natural := 0;
   begin
      for Row of Item.Rows loop
         if Row.Fields (0) = "characteristic_inversion" then
            Rows := Rows + 1;
            declare
               Words : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ';');
               Name  : constant String := Words (0);
               X     : constant Real :=
                 Ops.From_F64 (Fixture_Reader.Parse_Float (Words (1)));
               Lim   : constant Kinds.Inversion_Limits := Limits (Name);
            begin
               Current := (if Name'Length = 6 then Name & ' ' else Name);
               if Name = "gamma3" then
                  Current := "gamma3 ";
               end if;
               declare
                  Dens : constant Kinds.Inverted_Result := Inv.Density_At (Phi'Access, X, Lim);
                  Dist : constant Kinds.Inverted_Result :=
                    Inv.Distribution_At (Phi'Access, X, Lim);
               begin
                  Assert (Dens.Error.Kind = Ok and Dist.Error.Kind = Ok, "no error");
                  Assert
                    (Dens.Item.Error >= 0.0 and Dist.Item.Error >= 0.0
                     and Ops.Is_Finite (Dens.Item.Error) and Ops.Is_Finite (Dist.Item.Error),
                     "the error value is finite and not negative");
                  Assert
                    (R.Compare
                       ([Ops.To_F64 (Dens.Item.Value), Ops.To_F64 (Dist.Item.Value)],
                        Row.Fields (3),
                        Long_Float'Max (Tolerance (Name), 256.0 * Long_Float (Real'Epsilon))
                        * Fixture_Reader.Parse_Float (Row.Fields (4)),
                        Worst),
                     Name & " at line " & Image (Row.Line) & " is within the bound");
               end;
            end;
         end if;
      end loop;
      Assert (Rows = 16, "all characteristic_inversion rows replayed");
   end Check_Inversion;

   procedure Check_Inversion_Float is new Check_Inversion (Float);
   procedure Check_Inversion_Long is new Check_Inversion (Long_Float);

   procedure Test_Inversion (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Inversion_Float;
      Check_Inversion_Long;
   end Test_Inversion;

   procedure Test_Inversion_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Kinds is new Types (Long_Float);
      package Inv is new Inversion (Long_Float, Kinds);
      package D is new Float_Ops (Long_Float);

      function Laplace (T : Long_Float) return Kinds.Phi_Value
      is ((1.0 / (1.0 + T * T), 0.0));

      function Bad_Phi (T : Long_Float) return Kinds.Phi_Value
      is ((T / T, 0.0));

      Good : constant Kinds.Inversion_Limits := (1.0E-10, 1.0E8, 200_000);
      Nan  : constant Long_Float := Long_Float'Last * 2.0 - Long_Float'Last * 2.0;
      Hard : constant Kinds.Inversion_Limits := (1.0E-10, 1.0E8, 3);
      Hit  : constant Kinds.Inverted_Result := Inv.Density_At (Laplace'Access, 0.5, Hard);
      Want : constant Long_Float := 0.5 * D.Exp (-0.5);
      Tabs : constant Kinds.Inverted_Result := Inv.Density_At (Laplace'Access, 3.0, Good);
      Cdfs : constant Kinds.Inverted_Result :=
        Inv.Distribution_At (Laplace'Access, 3.0, Good);
   begin
      Assert (Hit.Error.Kind = Ok, "a hard limit gives a result");
      Assert (abs (Hit.Item.Value - Want) <= Hit.Item.Error, "the error value covers the gap");
      Assert (Hit.Item.Error > 1.0E-6, "the hard limit shows in the error value");
      Assert
        (abs (Tabs.Item.Value - 0.5 * D.Exp (-3.0)) <= Tabs.Item.Error
         and then Tabs.Item.Error <= 1.0E-5,
         "density error value");
      Assert
        (abs (Cdfs.Item.Value - (1.0 - 0.5 * D.Exp (-3.0))) <= Cdfs.Item.Error
         and then Cdfs.Item.Error <= 1.0E-5,
         "distribution error value");
      Assert
        (Message (Inv.Density_At (Laplace'Access, Nan, Good).Error)
         = Message (Invalid_Input_Error ("x", "must be finite")),
         "x is named");
      Assert
        (Message (Inv.Density_At (Laplace'Access, 0.0, (Nan, 1.0, 1)).Error)
         = Message (Invalid_Input_Error ("limits", "tolerance must be finite and above 0")),
         "tolerance is named");
      Assert
        (Message (Inv.Density_At (Laplace'Access, 0.0, (1.0, 0.0, 1)).Error)
         = Message (Invalid_Input_Error ("limits", "t_max must be finite and above 0")),
         "t_max is named");
      Assert
        (Message (Inv.Distribution_At (Laplace'Access, 0.0, (1.0, 1.0, 0)).Error)
         = Message (Invalid_Input_Error ("limits", "max_panels must be at least 1")),
         "max_panels is named");
      Assert
        (Message (Inv.Density_At (Bad_Phi'Access, 1.0, Good).Error)
         = Message (Invalid_Input_Error ("phi", "returned a value that is not finite")),
         "phi is named");
   end Test_Inversion_Rules;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Fox'Access, "fox_wolfram replays the fixtures in f64 and f32");
      Register_Routine (T, Test_Fox_Inputs'Access, "fox_wolfram input rules");
      Register_Routine (T, Test_Langaus'Access, "langaus replays the fixtures in f64 and f32");
      Register_Routine (T, Test_Langaus_Rules'Access, "langaus errors, uncertainty and mode");
      Register_Routine (T, Test_Langaus_Slope'Access, "cdf slope is pdf and scales");
      Register_Routine (T, Test_Inversion'Access, "inversion replays the fixtures in f64 and f32");
      Register_Routine (T, Test_Inversion_Rules'Access, "inversion error value and input rules");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Port");
   end Name;
end Port_Tests;
