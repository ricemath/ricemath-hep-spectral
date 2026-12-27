with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Hep_Spectral.Energy_Loss;
with Ricemath_Hep_Spectral.Float_Ops;
with Ricemath_Hep_Spectral.Fox_Wolfram;
with Ricemath_Hep_Spectral.Inversion;
with Ricemath_Hep_Spectral.Jet_Image;
with Ricemath_Hep_Spectral.Pileup;
with Ricemath_Hep_Spectral.Pulse;
with Ricemath_Hep_Spectral.Smear;
with Ricemath_Hep_Spectral.Transverse;
with Ricemath_Hep_Spectral.Tune;
with Ricemath_Hep_Spectral.Types;
with Ricemath_Hep_Spectral.Waveform;

package body Port_Tests is
   use AUnit.Assertions;
   use Ricemath_Hep_Spectral;

   Values_Path : constant String := "tests/fixtures/values.tsv";
   --  The gate runs the tests from the root of the repository.

   --  Columns of the fixture: function, args, error, value, scale.

   function Infinity return Long_Float;
   function Not_A_Number return Long_Float;

   function Infinity return Long_Float is
      Big : Long_Float := Long_Float'Last;
   begin
      Big := Big * 2.0;
      return Big;
   end Infinity;

   function Not_A_Number return Long_Float is
      Big : constant Long_Float := Infinity;
   begin
      return Big - Big;
   end Not_A_Number;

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
         if Row.Fields (0) = "fox_wolfram" and then Row.Fields (2) = "" then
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

      use type Kinds.Real_List;

      Zero   : constant Kinds.Vector3 := [others => 0.0];
      One     : constant Kinds.Vector3 := [others => 1.0];
      Not_Num : constant Kinds.Vector3 :=
        [1 => Real (Not_A_Number), 2 => 0.0, 3 => 0.0];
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
        (Error.Kind = Length, "empty out is a length error");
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
         if Row.Fields (0) = "langaus" and then Row.Fields (2) = "" then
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
      Nan   : constant Long_Float := Not_A_Number;
      Inf   : constant Long_Float := Infinity;
      Names : constant array (1 .. 4) of Kinds.Real_Result :=
        [Loss.Pdf (Nan, P),
         Loss.Cdf (Inf, P),
         Loss.Pdf (0.0, (0.0, 0.0, 0.5)),
         Loss.Cdf (0.0, (0.0, 1.0, -1.0))];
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
      Assert
        (Names (1).Error.Kind = Invalid_Input
         and then Message (Names (1).Error) = Message (Invalid_Input_Error ("x", "must be finite")),
         "x is named");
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

      type Law is (Normal, Cauchy, Laplace, Gamma3);

      Current : Law := Normal;

      function Phi (T : Real) return Kinds.Phi_Value;

      function Phi (T : Real) return Kinds.Phi_Value is
         V  : constant Long_Float := Ops.To_F64 (T);
         Q  : constant Long_Float := 1.0 + V * V;
         Dn : constant Long_Float := Q * Q * Q;
      begin
         case Current is
            when Normal =>
               return (Ops.From_F64 (D.Exp (-0.5 * V * V)), 0.0);

            when Cauchy =>
               return (Ops.From_F64 (D.Exp (-V)), 0.0);

            when Laplace =>
               return (Ops.From_F64 (1.0 / Q), 0.0);

            when Gamma3 =>
               return
                 (Ops.From_F64 ((1.0 - 3.0 * V * V) / Dn),
                  Ops.From_F64 ((3.0 * V - V * V * V) / Dn));
         end case;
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
         if Row.Fields (0) = "characteristic_inversion" and then Row.Fields (2) = "" then
            Rows := Rows + 1;
            declare
               Words : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ';');
               Name  : constant String := Words (0);
               X     : constant Real :=
                 Ops.From_F64 (Fixture_Reader.Parse_Float (Words (1)));
               Lim   : constant Kinds.Inversion_Limits := Limits (Name);
            begin
               Current := Law'Value (Name);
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
      is ((Not_A_Number * T, 0.0));

      Good : constant Kinds.Inversion_Limits := (1.0E-10, 1.0E8, 200_000);
      Nan  : constant Long_Float := Not_A_Number;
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

   generic
      type Real is digits <>;
      with package Kinds is new Types (Real);
   function Parse_List (Text : String) return Kinds.Real_List;
   --  A list with commas as values of Real, through the f64 value.

   function Parse_List (Text : String) return Kinds.Real_List is
      package Ops is new Float_Ops (Real);
      Words  : constant Fixture_Reader.String_Vectors.Vector :=
        Fixture_Reader.Split (Text, ',');
      Result : Kinds.Real_List (1 .. Natural (Words.Length));
   begin
      for K in Result'Range loop
         Result (K) :=
           Ops.From_F64 (Fixture_Reader.Parse_Float (Words (K - 1)));
      end loop;
      return Result;
   end Parse_List;

   generic
      type Real is digits <>;
   procedure Check_Pileup;
   --  Replay of compound_poisson and the Rust tests of the module.

   procedure Check_Pileup is
      package Kinds is new Types (Real);
      package Pile is new Pileup (Real, Kinds);
      package R is new Replay (Real);
      package Ops is new Float_Ops (Real);
      function List is new Parse_List (Real, Kinds);

      Item  : constant Fixture_Reader.Table := Fixture_Reader.Read (Values_Path);
      Worst : Long_Float := 0.0;
      Rows  : Natural := 0;
      Error : Error_Value;
      Size  : Natural;
   begin
      for Row of Item.Rows loop
         if Row.Fields (0) = "compound_poisson" and then Row.Fields (2) = "" then
            Rows := Rows + 1;
            declare
               Args   : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ';');
               Mean   : constant Real :=
                 Ops.From_F64 (Fixture_Reader.Parse_Float (Args (0)));
               Single : constant Kinds.Real_List := List (Args (1));
               Count  : constant Natural :=
                 Natural (Fixture_Reader.Split (Row.Fields (3), ',').Length);
               Output : Kinds.Real_List (1 .. Count) := [others => 0.0];
               Got    : R.Value_List (1 .. Count);
               Bound  : constant Long_Float := R.Limit (256.0, Row.Fields (4));
            begin
               Pile.Compound_Poisson_Scratch_Len
                 (Count, Single'Length, Size, Error);
               Assert (Error.Kind = Ok, "scratch length");
               declare
                  Scratch : Kinds.Real_List (1 .. Size) := [others => 0.0];
               begin
                  Pile.Compound_Poisson (Mean, Single, Output, Scratch, Error);
               end;
               Assert (Error.Kind = Ok, "fft: no error");
               for K in Got'Range loop
                  Got (K) := Ops.To_F64 (Output (K));
               end loop;
               Assert
                 (R.Compare (Got, Row.Fields (3), Bound, Worst),
                  "fft row at line " & Image (Row.Line));
               Pile.Compound_Poisson_Panjer (Mean, Single, Output, Error);
               Assert (Error.Kind = Ok, "panjer: no error");
               for K in Got'Range loop
                  Got (K) := Ops.To_F64 (Output (K));
               end loop;
               Assert
                 (R.Compare (Got, Row.Fields (3), Bound, Worst),
                  "panjer row at line " & Image (Row.Line));
            end;
         end if;
      end loop;
      Assert (Rows = 6, "all compound_poisson rows replayed");
   end Check_Pileup;

   procedure Check_Pileup_Float is new Check_Pileup (Float);
   procedure Check_Pileup_Long is new Check_Pileup (Long_Float);

   procedure Test_Pileup (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Pileup_Float;
      Check_Pileup_Long;
   end Test_Pileup;

   generic
      type Real is digits <>;
   procedure Check_Pileup_Rules;

   procedure Check_Pileup_Rules is
      package Kinds is new Types (Real);
      package Pile is new Pileup (Real, Kinds);

      use type Kinds.Real_List;

      Two    : constant Kinds.Real_List := [0.0, 1.0];
      Out3   : Kinds.Real_List (1 .. 3) := [others => 7.0];
      Sd3    : Kinds.Real_List (1 .. 3) := [others => 7.0];
      Empty  : Kinds.Real_List (1 .. 0) := [];
      Short  : Kinds.Real_List (1 .. 4) := [others => 0.0];
      Size   : Natural;
      Error  : Error_Value;
      Scale  : Kinds.Real_List (1 .. 32) := [others => 0.0];
      Tol    : constant Real := 1.0E-5;
   begin
      Pile.Compound_Poisson_Scratch_Len (40, 4, Size, Error);
      Assert (Error.Kind = Ok and then Size = 2 * 256, "scratch length 512");
      Pile.Compound_Poisson_Scratch_Len (0, 4, Size, Error);
      Assert (Message (Error) = "out: length 0, expected 1", "empty out");
      Pile.Compound_Poisson_Scratch_Len (4, 0, Size, Error);
      Assert (Message (Error) = "single: length 0, expected 1", "empty single");
      Pile.Compound_Poisson_Scratch_Len (2**29, 1, Size, Error);
      Assert (Error.Kind = Overflow, "a grid above 2**30 overflows");
      Pile.Compound_Poisson (1.0, Two, Out3, Scale, Error);
      Assert (Error.Kind = Ok, "the example runs");
      Assert (abs (Out3 (2) - Real (0.36787944117144233)) < Tol, "Poisson (1)");
      Pile.Compound_Poisson (-1.0, Two, Out3, Scale, Error);
      Assert
        (Message (Error) = "mean: must be finite and not negative", "mean");
      Pile.Compound_Poisson (Real (Infinity), Two, Out3, Scale, Error);
      Assert (Error.Kind = Invalid_Input, "mean is infinite");
      Pile.Compound_Poisson (1.0, Empty, Out3, Scale, Error);
      Assert (Message (Error) = "single: length 0, expected 1", "single");
      Pile.Compound_Poisson (1.0, [0.5, -0.5], Out3, Scale, Error);
      Assert
        (Message (Error) = "single: must be finite and not negative",
         "single value");
      Pile.Compound_Poisson (1.0, Two, Empty, Scale, Error);
      Assert (Message (Error) = "out: length 0, expected 1", "out");
      Out3 := [others => 7.0];
      Pile.Compound_Poisson (1.0, Two, Out3, Short, Error);
      Assert
        (Message (Error) = "scratch: length 4, expected 32", "scratch short");
      Assert (Out3 = [7.0, 7.0, 7.0], "out is unchanged after an error");
      Pile.Compound_Poisson_Panjer (1.0, Two, Out3, Error);
      Assert (Error.Kind = Ok, "panjer example");
      Assert
        (abs (Out3 (3) - Real (0.18393972058572117)) < Tol, "panjer k = 2");
      Pile.Compound_Poisson_U
        (1.0, Two, 0.0, [0.0], Out3, Sd3, Scale, Error);
      Assert (Error.Kind = Ok, "u example");
      Assert (Sd3 = [0.0, 0.0, 0.0], "zero uncertainty gives zero");
      Pile.Compound_Poisson_U
        (1.0, Two, 0.1, [0.1], Out3, Sd3, Scale, Error);
      Assert (Error.Kind = Ok and then Sd3 (1) > 0.0, "a mean error counts");
      Pile.Compound_Poisson_U
        (1.0, Two, -0.1, [0.1], Out3, Sd3, Scale, Error);
      Assert
        (Message (Error) = "std_dev: must be finite and not negative",
         "negative std_mean");
      Pile.Compound_Poisson_U
        (1.0, Two, 0.1, [0.1, 0.1, 0.1], Out3, Sd3, Scale, Error);
      Assert
        (Message (Error) = "std_dev: length 3, expected 2", "std_single length");
      Pile.Compound_Poisson_U
        (1.0, Two, 0.1, [0.1], Out3, Short (1 .. 2), Scale, Error);
      Assert
        (Message (Error) = "out_std_dev: length 2, expected 3",
         "out_std_dev short");
   end Check_Pileup_Rules;

   procedure Check_Pileup_Rules_Float is new Check_Pileup_Rules (Float);
   procedure Check_Pileup_Rules_Long is new Check_Pileup_Rules (Long_Float);

   procedure Test_Pileup_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Pileup_Rules_Float;
      Check_Pileup_Rules_Long;
   end Test_Pileup_Rules;

   generic
      type Real is digits <>;
   procedure Check_Pulse;
   --  Replay of optimal_filter and the Rust tests of the module.

   procedure Check_Pulse is
      package Kinds is new Types (Real);
      package Filter is new Pulse (Real, Kinds);
      package R is new Replay (Real);
      package Ops is new Float_Ops (Real);
      function List is new Parse_List (Real, Kinds);

      Item  : constant Fixture_Reader.Table := Fixture_Reader.Read (Values_Path);
      Worst : Long_Float := 0.0;
      Rows  : Natural := 0;
   begin
      for Row of Item.Rows loop
         if Row.Fields (0) = "optimal_filter" and then Row.Fields (2) = "" then
            Rows := Rows + 1;
            declare
               Args  : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ';');
               P     : constant Kinds.Real_List := List (Args (0));
               S     : constant Kinds.Real_List := List (Args (1));
               C     : constant Kinds.Real_List := List (Args (2));
               N     : constant Natural := P'Length;
               A     : Kinds.Real_List (1 .. N) := [others => 0.0];
               B     : Kinds.Real_List (1 .. N) := [others => 0.0];
               Work  : Kinds.Real_List (1 .. N * N + 2 * N) := [others => 0.0];
               Got   : R.Value_List (1 .. 2 * N);
               Bound : constant Long_Float := R.Limit (512.0, Row.Fields (4));
               Va    : Real;
               Vb    : Real;
               Error : Error_Value;
               Direct : Real;
            begin
               Filter.Optimal_Filter (P, S, C, A, B, Work, Va, Vb, Error);
               Assert (Error.Kind = Ok, "row " & Image (Row.Line) & ": no error");
               for K in 1 .. N loop
                  Got (K) := Ops.To_F64 (A (K));
                  Got (N + K) := Ops.To_F64 (B (K));
               end loop;
               Assert
                 (R.Compare (Got, Row.Fields (3), Bound, Worst),
                  "row at line " & Image (Row.Line) & " is within the bound");
               Direct := 0.0;
               for I in 1 .. N loop
                  for J in 1 .. N loop
                     Direct := Direct + A (I) * C ((I - 1) * N + J) * A (J);
                  end loop;
               end loop;
               Assert
                 (R.Within (Ops.To_F64 (Direct), Ops.To_F64 (Va), Bound),
                  "a.C.a is the variance");
               Direct := 0.0;
               for I in 1 .. N loop
                  for J in 1 .. N loop
                     Direct := Direct + B (I) * C ((I - 1) * N + J) * B (J);
                  end loop;
               end loop;
               Assert
                 (R.Within (Ops.To_F64 (Direct), Ops.To_F64 (Vb), Bound),
                  "b.C.b is the variance");
            end;
         end if;
      end loop;
      Assert (Rows = 3, "all optimal_filter rows replayed");
   end Check_Pulse;

   procedure Check_Pulse_Float is new Check_Pulse (Float);
   procedure Check_Pulse_Long is new Check_Pulse (Long_Float);

   procedure Test_Pulse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Pulse_Float;
      Check_Pulse_Long;
   end Test_Pulse;

   generic
      type Real is digits <>;
   procedure Check_Pulse_Rules;

   procedure Check_Pulse_Rules is
      package Kinds is new Types (Real);
      package Filter is new Pulse (Real, Kinds);

      use type Kinds.Real_List;

      A, B   : Kinds.Real_List (1 .. 2) := [others => 7.0];
      Work   : Kinds.Real_List (1 .. 8) := [others => 0.0];
      Short  : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Va, Vb : Real;
      Amp    : Real;
      Amp_T  : Real;
      Sa, Sb : Real;
      Error  : Error_Value;
      Tol    : constant Real := 1.0E-5;
      Cov    : constant Kinds.Real_List := [1.0, 0.0, 0.0, 4.0];
   begin
      Filter.Optimal_Filter
        ([1.0, 0.0], [0.0, 1.0], Cov, A, B, Work, Va, Vb, Error);
      Assert (Error.Kind = Ok, "example runs");
      Assert (Va = 1.0 and then Vb = 4.0, "variances (1, 4)");
      Filter.Apply_Filter ([3.0, -0.6], A, B, Amp, Amp_T, Error);
      Assert (Error.Kind = Ok and then Amp = 3.0, "amplitude 3");
      Assert (abs (Amp_T - 0.6) < Tol, "amplitude times time 0.6");
      Filter.Apply_Filter ([2.0, -0.5], [1.0, 0.0], [0.0, -1.0], Amp, Amp_T, Error);
      Assert (Amp = 2.0 and then Amp_T = 0.5, "apply_filter example");
      Filter.Apply_Filter_U
        ([2.0, -0.5], [1.0, 0.0], [0.0, -1.0], [0.2], Amp, Amp_T, Sa, Sb,
         Error);
      Assert (Error.Kind = Ok, "apply_filter_u example");
      Assert (Sa = 0.2 and then Sb = 0.2, "uncertainties (0.2, 0.2)");
      A := [7.0, 7.0];
      Filter.Optimal_Filter ([1.0], [1.0], [1.0], A, B, Work, Va, Vb, Error);
      Assert (Message (Error) = "pulse: length 1, expected 2", "short pulse");
      Filter.Optimal_Filter
        ([1.0, 2.0], [1.0], Cov, A, B, Work, Va, Vb, Error);
      Assert (Message (Error) = "slope: length 1, expected 2", "slope length");
      Filter.Optimal_Filter
        ([1.0, 2.0], [1.0, 2.0], Cov, A, B, Work, Va, Vb, Error);
      Assert
        (Message (Error) = "slope: templates must be independent",
         "dependent templates");
      Filter.Optimal_Filter
        ([1.0, 0.0], [0.0, 1.0], [1.0, 0.5, 0.0, 4.0], A, B, Work, Va, Vb,
         Error);
      Assert
        (Message (Error) = "covariance: must be symmetric", "not symmetric");
      Filter.Optimal_Filter
        ([1.0, 0.0], [0.0, 1.0], [1.0, 0.0, 0.0, -4.0], A, B, Work, Va, Vb,
         Error);
      Assert
        (Message (Error) = "covariance: must be positive definite",
         "not positive definite");
      Filter.Optimal_Filter
        ([1.0, 0.0], [0.0, 1.0], Cov, A, B, Short, Va, Vb, Error);
      Assert (Message (Error) = "work: length 3, expected 8", "short work");
      A := [7.0, 7.0];
      Filter.Optimal_Filter
        ([1.0, Real'Last], [0.0, 1.0], Cov, A, B, Work, Va, Vb, Error);
      Assert (Error.Kind = Overflow, "overflow in the products");
      Assert (A = [7.0, 7.0], "weights are unchanged after an error");
      Filter.Apply_Filter ([1.0], [1.0, 2.0], [1.0], Amp, Amp_T, Error);
      Assert
        (Message (Error) = "amplitude_weights: length 2, expected 1",
         "weights length");
      Filter.Apply_Filter ([Real'Last, Real'Last], [2.0, 2.0], [1.0, 1.0],
                           Amp, Amp_T, Error);
      Assert (Error.Kind = Overflow, "apply_filter overflow");
      Filter.Apply_Filter_U
        ([1.0], [1.0], [1.0], [-1.0], Amp, Amp_T, Sa, Sb, Error);
      Assert
        (Message (Error) = "std_dev: must be finite and not negative",
         "negative std_dev");
   end Check_Pulse_Rules;

   procedure Check_Pulse_Rules_Float is new Check_Pulse_Rules (Float);
   procedure Check_Pulse_Rules_Long is new Check_Pulse_Rules (Long_Float);

   procedure Test_Pulse_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Pulse_Rules_Float;
      Check_Pulse_Rules_Long;
   end Test_Pulse_Rules;

   generic
      type Real is digits <>;
   procedure Check_Jet_Image;
   --  Replay of jet_image_filter.

   procedure Check_Jet_Image is
      package Kinds is new Types (Real);
      package Fox is new Fox_Wolfram (Real, Kinds);
      package Jet is new Jet_Image (Real, Kinds, Fox);
      package R is new Replay (Real);
      package Ops is new Float_Ops (Real);
      function List is new Parse_List (Real, Kinds);

      Item  : constant Fixture_Reader.Table := Fixture_Reader.Read (Values_Path);
      Worst : Long_Float := 0.0;
      Rows  : Natural := 0;
   begin
      for Row of Item.Rows loop
         if Row.Fields (0) = "jet_image_filter" and then Row.Fields (2) = "" then
            Rows := Rows + 1;
            declare
               Args   : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ';');
               Height : constant Natural := Natural'Value (Args (0));
               Width  : constant Natural := Natural'Value (Args (1));
               Pix    : constant Kinds.Real_List := List (Args (2));
               Tap    : constant Kinds.Real_List := List (Args (5));
               Output : Kinds.Real_List (1 .. Height * Width) := [others => 0.0];
               Line   : Kinds.Real_List (1 .. Width) := [others => 0.0];
               Got    : R.Value_List (Output'Range);
               Error  : Error_Value;
            begin
               Jet.Jet_Image_Filter
                 (Pix, Height, Width, Tap, Natural'Value (Args (3)),
                  Natural'Value (Args (4)), Output, Line, Error);
               Assert (Error.Kind = Ok, "row " & Image (Row.Line) & ": no error");
               for K in Got'Range loop
                  Got (K) := Ops.To_F64 (Output (K));
               end loop;
               Assert
                 (R.Compare
                    (Got, Row.Fields (3), R.Limit (64.0, Row.Fields (4)), Worst),
                  "row at line " & Image (Row.Line) & " is within the bound");
            end;
         end if;
      end loop;
      Assert (Rows = 2, "all jet_image_filter rows replayed");
   end Check_Jet_Image;

   procedure Check_Jet_Image_Float is new Check_Jet_Image (Float);
   procedure Check_Jet_Image_Long is new Check_Jet_Image (Long_Float);

   procedure Test_Jet_Image (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Jet_Image_Float;
      Check_Jet_Image_Long;
   end Test_Jet_Image;

   generic
      type Real is digits <>;
   procedure Check_Jet_Rules;
   --  The Rust tests of src/image.rs: the examples and the input rules.

   procedure Check_Jet_Rules is
      package Kinds is new Types (Real);
      package Fox is new Fox_Wolfram (Real, Kinds);
      package Jet is new Jet_Image (Real, Kinds, Fox);

      use type Kinds.Real_List;

      Pix    : constant Kinds.Real_List := [1.0, 2.0, 3.0, 4.0];
      Copy   : constant Kinds.Real_List :=
        [0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
      Out4   : Kinds.Real_List (1 .. 4) := [others => 7.0];
      Line   : Kinds.Real_List (1 .. 4) := [others => 0.0];
      Out3   : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Sd3    : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Error  : Error_Value;
      Tol    : constant Real := 1.0E-5;
      Big    : constant Kinds.Real_List := [Real'Last, Real'Last];
      Mom    : constant Kinds.Momentum_List :=
        [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]];
      H3     : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Hu     : Kinds.Real_List (1 .. 3) := [others => 0.0];
   begin
      Jet.Jet_Image_Filter (Pix, 2, 2, Copy, 3, 3, Out4, Line, Error);
      Assert (Error.Kind = Ok and then Out4 = Pix, "the middle kernel copies");
      Out4 := [others => 7.0];
      Jet.Jet_Image_Filter (Pix, 0, 2, Copy, 3, 3, Out4, Line, Error);
      Assert (Message (Error) = "shape: must not be 0", "shape 0");
      Jet.Jet_Image_Filter (Pix, 2, 2, Copy, 4, 3, Out4, Line, Error);
      Assert
        (Message (Error) = "kernel_shape: must be odd in both sizes",
         "even kernel");
      Jet.Jet_Image_Filter (Pix, 2, 3, Copy, 3, 3, Out4, Line, Error);
      Assert (Message (Error) = "image: length 4, expected 6", "image length");
      Jet.Jet_Image_Filter (Pix, 2, 2, Copy (1 .. 8), 3, 3, Out4, Line, Error);
      Assert
        (Message (Error) = "kernel: length 8, expected 9", "kernel length");
      Jet.Jet_Image_Filter
        ([1.0, Real (Infinity), 3.0, 4.0], 2, 2, Copy, 3, 3, Out4, Line,
         Error);
      Assert
        (Message (Error) = "image: must be finite", "image is not finite");
      Jet.Jet_Image_Filter (Pix, 2, 2, Copy, 3, 3, Out4 (1 .. 3), Line, Error);
      Assert (Message (Error) = "out: length 3, expected 4", "out short");
      Jet.Jet_Image_Filter (Pix, 2, 2, Copy, 3, 3, Out4, Line (1 .. 1), Error);
      Assert
        (Message (Error) = "scratch: length 1, expected 2", "scratch short");
      Assert (Out4 = [7.0, 7.0, 7.0, 7.0], "out is unchanged after an error");
      Jet.Jet_Image_Filter
        (Big, 1, 2, [2.0, 2.0, 2.0], 1, 3, Out4, Line, Error);
      Assert (Error.Kind = Overflow, "overflow");
      Jet.Jet_Image_Filter_U
        ([1.0, 1.0, 1.0], [2.0], 1, 3, [0.5, 0.5, 0.5], 1, 3, Out3, Sd3,
         Line (1 .. 3), Error);
      Assert (Error.Kind = Ok, "u example");
      Assert (Out3 = [1.5, 1.5, 1.5], "values 1.5");
      Assert (abs (Sd3 (1) - Real (1.7320508075688772)) < Tol, "sd sqrt 3");
      Jet.Jet_Image_Filter_U
        ([1.0, 1.0, 1.0], [-2.0], 1, 3, [0.5, 0.5, 0.5], 1, 3, Out3, Sd3,
         Line (1 .. 3), Error);
      Assert
        (Message (Error) = "std_dev: must be finite and not negative",
         "negative std_dev");
      Jet.Jet_Image_Filter_U
        ([1.0, 1.0, 1.0], [1.0, 1.0], 1, 3, [0.5, 0.5, 0.5], 1, 3, Out3, Sd3,
         Line (1 .. 3), Error);
      Assert
        (Message (Error) = "std_dev: length 2, expected 3", "std_dev length");
      Jet.Jet_Image_Filter_U
        ([1.0, 1.0, 1.0], [1.0], 1, 3, [0.5, 0.5, 0.5], 1, 3, Out3,
         Sd3 (1 .. 2), Line (1 .. 3), Error);
      Assert
        (Message (Error) = "out_std_dev: length 2, expected 3",
         "out_std_dev short");
      Jet.Jet_Image_Filter_U
        ([1.0, 1.0, 1.0], [Real'Last], 1, 3, [2.0, 2.0, 2.0], 1, 3, Out3, Sd3,
         Line (1 .. 3), Error);
      Assert (Error.Kind = Overflow, "variance overflow");
      Assert (Out3 = [1.5, 1.5, 1.5], "out is unchanged after variance overflow");
      Fox.Fox_Wolfram (Mom, H3, Error);
      Jet.Fox_Wolfram_U (Mom, [[0.5, 0.5, 0.5]], Hu, Sd3, Error);
      Assert (Error.Kind = Ok, "fox_wolfram_u example");
      Assert (Hu = H3, "the same values as fox_wolfram");
      Assert (Hu = [1.0, 0.0, 1.0] and then Sd3 (1) = 0.0, "back to back");
      Jet.Fox_Wolfram_U (Mom, [[0.0, 0.0, 0.0]], Hu, Sd3, Error);
      Assert (Sd3 = [0.0, 0.0, 0.0], "zero std_dev gives zero");
      Jet.Fox_Wolfram_U
        ([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 1.0]],
         [[0.1, 0.1, 0.1]], Hu, Sd3, Error);
      Assert (Error.Kind = Ok and then Sd3 (2) > 0.0, "a spread is found");
      Jet.Fox_Wolfram_U
        (Mom, [[0.5, 0.5, 0.5], [1.0, 1.0, 1.0], [1.0, 1.0, 1.0]], Hu, Sd3,
         Error);
      Assert
        (Message (Error) = "std_dev: length 3, expected 2", "std_dev count");
      Jet.Fox_Wolfram_U (Mom, [[-0.5, 0.5, 0.5]], Hu, Sd3, Error);
      Assert
        (Message (Error) = "std_dev: must be finite and not negative",
         "negative component");
      Jet.Fox_Wolfram_U (Mom, [[0.5, 0.5, 0.5]], Hu, Sd3 (1 .. 2), Error);
      Assert
        (Message (Error) = "out_std_dev: length 2, expected 3",
         "out_std_dev shorter than out");
   end Check_Jet_Rules;

   procedure Check_Jet_Rules_Float is new Check_Jet_Rules (Float);
   procedure Check_Jet_Rules_Long is new Check_Jet_Rules (Long_Float);

   procedure Test_Jet_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Jet_Rules_Float;
      Check_Jet_Rules_Long;
   end Test_Jet_Rules;

   generic
      type Real is digits <>;
   procedure Check_Smear;
   --  Replay of smear and the Rust tests of src/smear.rs.

   procedure Check_Smear is
      package Kinds is new Types (Real);
      package Sm is new Smear (Real, Kinds);
      package R is new Replay (Real);
      package Ops is new Float_Ops (Real);
      function List is new Parse_List (Real, Kinds);

      Item  : constant Fixture_Reader.Table := Fixture_Reader.Read (Values_Path);
      Worst : Long_Float := 0.0;
      Rows  : Natural := 0;
      Error : Error_Value;
      Size  : Natural;
   begin
      for Row of Item.Rows loop
         if Row.Fields (0) = "smear" and then Row.Fields (2) = "" then
            Rows := Rows + 1;
            declare
               Args    : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ';');
               Step    : constant Real :=
                 Ops.From_F64 (Fixture_Reader.Parse_Float (Args (0)));
               Res     : constant Real :=
                 Ops.From_F64 (Fixture_Reader.Parse_Float (Args (1)));
               Density : constant Kinds.Real_List := List (Args (2));
               N       : constant Natural := Density'Length;
               Output  : Kinds.Real_List (1 .. N) := [others => 0.0];
               Got     : R.Value_List (1 .. N);
               Bound   : constant Long_Float := R.Limit (256.0, Row.Fields (4));
            begin
               Sm.Smear_Scratch_Len (N, Step, Res, Size, Error);
               Assert (Error.Kind = Ok, "scratch length");
               declare
                  Scratch : Kinds.Real_List (1 .. Size) := [others => 0.0];
               begin
                  Sm.Smear (Density, Step, Res, Output, Scratch, Error);
               end;
               Assert (Error.Kind = Ok, "smear: no error");
               for K in Got'Range loop
                  Got (K) := Ops.To_F64 (Output (K));
               end loop;
               Assert
                 (R.Compare (Got, Row.Fields (3), Bound, Worst),
                  "smear row at line " & Image (Row.Line));
            end;
         end if;
      end loop;
      Assert (Rows = 6, "all smear rows replayed");
   end Check_Smear;

   procedure Check_Smear_Float is new Check_Smear (Float);
   procedure Check_Smear_Long is new Check_Smear (Long_Float);

   procedure Test_Smear (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Smear_Float;
      Check_Smear_Long;
   end Test_Smear;

   generic
      type Real is digits <>;
   procedure Check_Smear_Rules;
   --  The Rust tests and examples of src/smear.rs.

   procedure Check_Smear_Rules is
      package Kinds is new Types (Real);
      package Sm is new Smear (Real, Kinds);
      package Ops is new Float_Ops (Real);
      use type Kinds.Real_List;

      Error : Error_Value;
      Size  : Natural;
      Tol  : constant Real := 1.0E3 * Real'Epsilon;
      Out3  : Kinds.Real_List (1 .. 3) := [others => 7.0];
      Sd3   : Kinds.Real_List (1 .. 3) := [others => 7.0];
   begin
      Sm.Smear_Scratch_Len (100, 0.25, 1.0, Size, Error);
      Assert (Error.Kind = Ok and then Size = 4 * 256, "scratch length 1024");
      Sm.Smear_Kernel_Scratch_Len (100, 5, Size, Error);
      Assert (Error.Kind = Ok and then Size = 4 * 128, "kernel scratch 512");
      Sm.Smear_Scratch_Len (4, 0.0, 1.0, Size, Error);
      Assert (Message (Error) = "step: must be finite and positive", "step");
      Sm.Smear_Scratch_Len (4, 1.0, -1.0, Size, Error);
      Assert
        (Message (Error) = "resolution: must be finite and not negative",
         "resolution");
      Sm.Smear_Scratch_Len (4, 1.0, 1.0E30, Size, Error);
      Assert (Message (Error) = "smear: arithmetic overflow" or else
              Error.Kind = Overflow, "grid above 2**30");
      declare
         Scratch : Kinds.Real_List (1 .. 256) := [others => 0.0];
         Kernel_Scratch : Kinds.Real_List (1 .. 256) := [others => 0.0];
      begin
         Sm.Smear_Kernel
           ([0.0, 1.0, 0.0], [0.25, 0.5, 0.25], Out3, Kernel_Scratch, Error);
         Assert
           (Error.Kind = Ok
            and then abs (Out3 (1) - 0.25) < Tol
            and then abs (Out3 (2) - 0.5) < Tol
            and then abs (Out3 (3) - 0.25) < Tol,
            "kernel example");
         Out3 := [others => 7.0];
         Sm.Smear ([], 1.0, 1.0, Out3, Scratch, Error);
         Assert (Message (Error) = "density: length 0, expected 1", "empty");
         Sm.Smear ([1.0, Real (Infinity), 3.0], 1.0, 1.0, Out3, Scratch, Error);
         Assert (Message (Error) = "density: must be finite", "not finite");
         Sm.Smear ([1.0, 2.0, 3.0], 1.0, 1.0, Out3 (1 .. 2), Scratch, Error);
         Assert (Message (Error) = "out: length 2, expected 3", "short out");
         Sm.Smear ([1.0, 2.0, 3.0], 1.0, 1.0, Out3, Scratch (1 .. 8), Error);
         Assert (Error.Kind = Length, "short scratch");
         Assert (Out3 = [7.0, 7.0, 7.0], "out is unchanged on error");
         Sm.Smear_Kernel ([1.0, 2.0], [1.0, 1.0], Out3, Scratch, Error);
         Assert
           (Message (Error) = "kernel: must have an odd length", "even kernel");
         Sm.Smear_Kernel ([1.0, 2.0], [], Out3, Scratch, Error);
         Assert (Message (Error) = "kernel: length 0, expected 1", "no kernel");
         Sm.Smear_U
           ([1.0, 1.0, 1.0], [0.1, 0.1], 1.0, 1.0, Out3, Sd3, Scratch, Error);
         Assert
           (Message (Error) = "std_dev: length 2, expected 3", "std_dev count");
         Sm.Smear_U
           ([1.0, 1.0, 1.0], [-0.1], 1.0, 1.0, Out3, Sd3, Scratch, Error);
         Assert
           (Message (Error) = "std_dev: must be finite and not negative",
            "negative std_dev");
         Sm.Smear_U
           ([1.0, 1.0, 1.0], [0.1], 1.0, 1.0, Out3, Sd3 (1 .. 2), Scratch,
            Error);
         Assert
           (Message (Error) = "out_std_dev: length 2, expected 3",
            "short out_std_dev");
         Sm.Smear_U
           ([1.0, 1.0, 1.0], [0.0], 1.0, 1.0, Out3, Sd3, Scratch, Error);
         Assert
           (Error.Kind = Ok and then Sd3 = [0.0, 0.0, 0.0],
            "zero std_dev gives zero");
      end;
      declare
         Out32   : Kinds.Real_List (1 .. 32);
         Sd32    : Kinds.Real_List (1 .. 32);
         Plain   : Kinds.Real_List (1 .. 32);
         Ones    : constant Kinds.Real_List (1 .. 32) := [others => 1.0];
         Scratch : Kinds.Real_List (1 .. 4 * 256) := [others => 0.0];
         Four    : Kinds.Real_List (1 .. 4);
         Sd4     : Kinds.Real_List (1 .. 4);
         Small   : Kinds.Real_List (1 .. 4 * 8) := [others => 0.0];
      begin
         Sm.Smear_U (Ones, [0.5], 1.0, 1.0, Out32, Sd32, Scratch, Error);
         Assert
           (Error.Kind = Ok and then Sd32 (16) > 0.0 and then Sd32 (16) < 0.5,
            "smear_u uncertainty is between 0 and std_dev");
         Sm.Smear (Ones, 1.0, 1.0, Plain, Scratch, Error);
         Assert (Plain = Out32, "smear_u values are those of smear");
         Sm.Smear_Kernel_U
           ([1.0, 1.0, 1.0, 1.0], [1.0], [0.5, 0.5, 0.5], Four, Sd4, Small,
            Error);
         Assert
           (Error.Kind = Ok
            and then abs (Sd4 (2) - 0.5 * Ops.Sqrt (3.0)) < Tol,
            "smear_kernel_u example");
      end;
   end Check_Smear_Rules;

   procedure Check_Smear_Rules_Float is new Check_Smear_Rules (Float);
   procedure Check_Smear_Rules_Long is new Check_Smear_Rules (Long_Float);

   procedure Test_Smear_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Smear_Rules_Float;
      Check_Smear_Rules_Long;
   end Test_Smear_Rules;

   generic
      type Real is digits <>;
   procedure Check_Transverse;
   --  Replay of transverse_momentum and the input rules of the module.

   procedure Check_Transverse is
      package Kinds is new Types (Real);
      package Tv is new Transverse (Real, Kinds);
      package Ops is new Float_Ops (Real);

      package Dbl is new Float_Ops (Long_Float);
      Gauss : Boolean := True;

      function Density (B : Real) return Real is
         X : constant Long_Float := Ops.To_F64 (B);
      begin
         if Gauss then
            return Ops.From_F64 (Dbl.Exp (-X * X / 2.0));
         end if;
         return Ops.From_F64 (1.0 / ((1.0 + X * X) * Dbl.Sqrt (1.0 + X * X)));
      end Density;

      function Identity (B : Real) return Real is (B);
      function Not_Finite (B : Real) return Real is (Real (Not_A_Number) + 0.0 * B);

      Item   : constant Fixture_Reader.Table := Fixture_Reader.Read (Values_Path);
      Rows   : Natural := 0;
      Result : Kinds.Inverted_Result;
   begin
      for Row of Item.Rows loop
         if Row.Fields (0) = "transverse_momentum" and then Row.Fields (2) = "" then
            Rows := Rows + 1;
            declare
               Args  : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ';');
               Q     : constant Real :=
                 Ops.From_F64 (Fixture_Reader.Parse_Float (Args (1)));
               Want  : constant Long_Float :=
                 Fixture_Reader.Parse_Float (Row.Fields (3));
               Scale : constant Long_Float :=
                 Fixture_Reader.Parse_Float (Row.Fields (4));
               Limit : constant Long_Float :=
                 Long_Float'Max (512.0 * Long_Float (Real'Epsilon), 1.0E-10)
                 * Scale;
               Diff  : Long_Float;
            begin
               Gauss := Args (0) = "gauss";
               Result := Tv.Transverse_Momentum (Density'Access, Q, 0.001, 4096);
               Assert (Result.Error.Kind = Ok, "no error");
               Diff := abs (Ops.To_F64 (Result.Item.Value) - Want);
               Assert (Diff <= Limit, "value at line " & Image (Row.Line));
               Assert
                 (Ops.Is_Finite (Result.Item.Error)
                  and then Result.Item.Error >= 0.0
                  and then Diff <= Ops.To_F64 (Result.Item.Error) + Limit,
                  "error value at line " & Image (Row.Line));
            end;
         end if;
      end loop;
      Assert (Rows = 8, "all transverse_momentum rows replayed");
      Result := Tv.Transverse_Momentum (Identity'Access, 0.0, 0.01, 32);
      Assert (Message (Result.Error) = "q: must be finite and above zero", "q 0");
      Result := Tv.Transverse_Momentum (Identity'Access, Real (Infinity), 0.01, 32);
      Assert (Result.Error.Kind = Invalid_Input, "q infinite");
      Result := Tv.Transverse_Momentum (Identity'Access, 1.0, -0.01, 32);
      Assert
        (Message (Result.Error) = "step: must be finite and above zero", "step");
      Result := Tv.Transverse_Momentum (Identity'Access, 1.0, 0.01, 0);
      Assert
        (Message (Result.Error) = "terms: must be positive and fit u32", "terms");
      Result := Tv.Transverse_Momentum (Not_Finite'Access, 1.0, 0.01, 32);
      Assert
        (Message (Result.Error) = "f: must return finite values", "f is named");
   end Check_Transverse;

   procedure Check_Transverse_Float is new Check_Transverse (Float);
   procedure Check_Transverse_Long is new Check_Transverse (Long_Float);

   procedure Test_Transverse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Transverse_Float;
      Check_Transverse_Long;
   end Test_Transverse;

   generic
      type Real is digits <>;
   procedure Check_Tune;
   --  Replay of beam_tune and the Rust tests of src/tune.rs.

   procedure Check_Tune is
      package Kinds is new Types (Real);
      package Tn is new Tune (Real, Kinds);
      package Ops is new Float_Ops (Real);
      package Ref is new Float_Ops (Long_Float);

      Tau : constant Long_Float := 6.283185307179586;

      function Signal (N : Natural; Tune, Phase : Long_Float) return Kinds.Real_List is
         Result : Kinds.Real_List (1 .. N);
      begin
         for J in Result'Range loop
            Result (J) :=
              Ops.From_F64
                (Ref.Cos (Tau * (Tune * Long_Float (J - 1) + Phase)));
         end loop;
         return Result;
      end Signal;

      Item  : constant Fixture_Reader.Table := Fixture_Reader.Read (Values_Path);
      Rows  : Natural := 0;
      Error : Error_Value;
      Value : Real;
      Sd    : Real;
   begin
      for Row of Item.Rows loop
         if Row.Fields (0) = "beam_tune" and then Row.Fields (2) = "" then
            Rows := Rows + 1;
            declare
               Args  : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ';');
               N     : constant Natural := Natural (Long_Float'Rounding (Fixture_Reader.Parse_Float (Args (0))));
               Phase : constant Long_Float := Fixture_Reader.Parse_Float (Args (1));
               Want  : constant Long_Float := Fixture_Reader.Parse_Float (Row.Fields (3));
               Scale : constant Long_Float := Fixture_Reader.Parse_Float (Row.Fields (4));
               X     : constant Kinds.Real_List := Signal (N, Want, Phase);
               Work  : Kinds.Real_List (1 .. N) := [others => 0.0];
            begin
               Tn.Beam_Tune (X, Work, Value, Error);
               Assert (Error.Kind = Ok, "no error");
               Assert
                 (abs (Ops.To_F64 (Value) - Want)
                  <= Long_Float'Max (32.0 * Long_Float (Real'Epsilon), 1.0E-6) * Scale,
                  "tune at line " & Image (Row.Line));
            end;
         end if;
      end loop;
      Assert (Rows = 8, "all beam_tune rows replayed");
      declare
         X    : constant Kinds.Real_List := Signal (64, 0.25, 0.0);
         Work : Kinds.Real_List (1 .. 64) := [others => 0.0];
      begin
         Tn.Beam_Tune_U (X, [0.001], Work, Value, Sd, Error);
         Assert
           (Error.Kind = Ok and then abs (Ops.To_F64 (Value) - 0.25) < 1.0E-6
            and then Sd > 0.0,
            "beam_tune_u example");
         Tn.Beam_Tune_U (X, [0.0], Work, Value, Sd, Error);
         Assert (Error.Kind = Ok and then Sd = 0.0, "zero std_dev gives zero");
         Tn.Beam_Tune_U (X, [-1.0], Work, Value, Sd, Error);
         Assert
           (Message (Error) = "std_dev: must be finite and not negative",
            "negative std_dev");
         Tn.Beam_Tune (X, Work (1 .. 63), Value, Error);
         Assert (Message (Error) = "work: length 63, expected 64", "short work");
         Tn.Beam_Tune (X (1 .. 3), Work, Value, Error);
         Assert
           (Message (Error) = "turns: needs at least four samples", "three turns");
         Tn.Beam_Tune ([0.0, 0.0, 0.0, 0.0], Work, Value, Error);
         Assert
           (Message (Error) = "turns: must have a nonzero sample", "all zero");
         Tn.Beam_Tune ([1.0, Real (Infinity), 1.0, 1.0], Work, Value, Error);
         Assert (Message (Error) = "turns: must be finite", "not finite");
      end;
   end Check_Tune;

   procedure Check_Tune_Float is new Check_Tune (Float);
   procedure Check_Tune_Long is new Check_Tune (Long_Float);

   procedure Test_Tune (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Tune_Float;
      Check_Tune_Long;
   end Test_Tune;

   generic
      type Real is digits <>;
   procedure Check_Waveform;
   --  Replay of wiener_deconvolve and the examples of src/waveform.rs.

   procedure Check_Waveform is
      package Kinds is new Types (Real);
      package Wf is new Waveform (Real, Kinds);
      use type Kinds.Real_List;
      package R is new Replay (Real);
      package Ops is new Float_Ops (Real);
      function List is new Parse_List (Real, Kinds);

      Item  : constant Fixture_Reader.Table := Fixture_Reader.Read (Values_Path);
      Worst : Long_Float := 0.0;
      Rows  : Natural := 0;
      Error : Error_Value;
   begin
      for Row of Item.Rows loop
         if Row.Fields (0) = "wiener_deconvolve" and then Row.Fields (2) = "" then
            Rows := Rows + 1;
            declare
               Args   : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ';');
               Data   : constant Kinds.Real_List := List (Args (0));
               Resp   : constant Kinds.Real_List := List (Args (1));
               Noise  : constant Kinds.Real_List := List (Args (2));
               Signal : constant Kinds.Real_List := List (Args (3));
               N      : constant Natural := Data'Length;
               Output : Kinds.Real_List (1 .. N) := [others => 0.0];
               Scr    : Kinds.Real_List (1 .. 6 * N) := [others => 0.0];
               Got    : R.Value_List (1 .. N);
            begin
               Wf.Wiener_Deconvolve (Data, Resp, Noise, Signal, Output, Scr, Error);
               Assert (Error.Kind = Ok, "no error");
               for K in Got'Range loop
                  Got (K) := Ops.To_F64 (Output (K));
               end loop;
               Assert
                 (R.Compare
                    (Got, Row.Fields (3), R.Limit (256.0, Row.Fields (4)), Worst),
                  "wiener row at line " & Image (Row.Line));
            end;
         end if;
      end loop;
      Assert (Rows = 2, "all wiener_deconvolve rows replayed");
      declare
         Out2    : Kinds.Real_List (1 .. 2) := [others => 7.0];
         Sd      : Kinds.Real_List (1 .. 2) := [others => 7.0];
         Scratch : Kinds.Real_List (1 .. 12) := [others => 0.0];
         Ones    : constant Kinds.Real_List := [1.0, 1.0];
         Out3    : Kinds.Real_List (1 .. 3) := [others => 7.0];
         Scr3    : Kinds.Real_List (1 .. 18) := [others => 0.0];
         Direct_Sd : Kinds.Real_List (1 .. 3);
      begin
         Wf.Wiener_Deconvolve
           ([2.0, 4.0], [1.0, 0.0], Ones, Ones, Out2, Scratch, Error);
         Assert (Error.Kind = Ok and then Out2 = [1.0, 2.0], "example");
         Wf.Wiener_Deconvolve_U
           ([2.0, 4.0], [1.0, 0.0], Ones, Ones, [0.2], Out2, Sd, Scratch, Error);
         Assert
           (Error.Kind = Ok
            and then abs (Ops.To_F64 (Sd (1)) - 0.1) < 1.0E-5,
            "uncertainty example");
         Wf.Wiener_Deconvolve_U
           ([2.0, 4.0], [1.0, 0.0], Ones, Ones, [0.0], Out2, Sd, Scratch, Error);
         Assert (Error.Kind = Ok and then Sd = [0.0, 0.0], "zero std_dev");
         Wf.Wiener_Deconvolve_U
           ([1.0, 2.0, 3.0], [1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0],
            [0.1], Out3, Direct_Sd, Scr3, Error);
         Assert
           (Error.Kind = Ok and then abs (Ops.To_F64 (Out3 (2)) - 2.0) < 1.0E-5,
            "direct DFT of length 3 returns the data for a unit response");
         Wf.Wiener_Deconvolve ([], [], [], [], Out2, Scratch, Error);
         Assert (Message (Error) = "data: length 0, expected 1", "empty data");
         Wf.Wiener_Deconvolve
           ([2.0, 4.0], [1.0], Ones, Ones, Out2, Scratch, Error);
         Assert
           (Message (Error) = "response: length 1, expected 2", "short response");
         Wf.Wiener_Deconvolve
           ([2.0, 4.0], [1.0, 0.0], [-1.0, 0.0], Ones, Out2, Scratch, Error);
         Assert
           (Message (Error) = "noise_power: must not be negative", "noise");
         Wf.Wiener_Deconvolve
           ([2.0, 4.0], [1.0, 0.0], Ones, [1.0, 0.0], Out2, Scratch, Error);
         Assert
           (Message (Error) = "signal_power: must be positive", "signal");
         Wf.Wiener_Deconvolve
           ([2.0, 4.0], [0.0, 0.0], [0.0, 0.0], Ones, Out2, Scratch, Error);
         Assert
           (Message (Error) = "response: filter denominator must be positive",
            "zero denominator");
         Wf.Wiener_Deconvolve
           ([2.0, 4.0], [1.0, 0.0], Ones, Ones, Out2 (1 .. 1), Scratch, Error);
         Assert (Message (Error) = "out: length 1, expected 2", "short out");
         Wf.Wiener_Deconvolve
           ([2.0, 4.0], [1.0, 0.0], Ones, Ones, Out2, Scratch (1 .. 11), Error);
         Assert
           (Message (Error) = "scratch: length 11, expected 12", "short scratch");
         Wf.Wiener_Deconvolve_U
           ([2.0, 4.0], [1.0, 0.0], Ones, Ones, [0.1, 0.1, 0.1], Out2, Sd,
            Scratch, Error);
         Assert (Error.Kind = Length, "std_dev count");
         Wf.Wiener_Deconvolve_U
           ([2.0, 4.0], [1.0, 0.0], Ones, Ones, [0.1], Out2, Sd (1 .. 1),
            Scratch, Error);
         Assert
           (Message (Error) = "out_std_dev: length 1, expected 2", "short sd");
      end;
   end Check_Waveform;

   procedure Check_Waveform_Float is new Check_Waveform (Float);
   procedure Check_Waveform_Long is new Check_Waveform (Long_Float);

   procedure Test_Waveform (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Waveform_Float;
      Check_Waveform_Long;
   end Test_Waveform;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Smear'Access, "smear replays the fixtures in f64 and f32");
      Register_Routine (T, Test_Smear_Rules'Access, "smear rules and examples");
      Register_Routine (T, Test_Transverse'Access, "transverse_momentum replays the fixtures and rules");
      Register_Routine (T, Test_Tune'Access, "beam_tune replays the fixtures and rules");
      Register_Routine (T, Test_Waveform'Access, "wiener_deconvolve replays the fixtures and rules");
      Register_Routine (T, Test_Fox'Access, "fox_wolfram replays the fixtures in f64 and f32");
      Register_Routine (T, Test_Fox_Inputs'Access, "fox_wolfram input rules");
      Register_Routine (T, Test_Langaus'Access, "langaus replays the fixtures in f64 and f32");
      Register_Routine (T, Test_Langaus_Rules'Access, "langaus errors, uncertainty and mode");
      Register_Routine (T, Test_Langaus_Slope'Access, "cdf slope is pdf and scales");
      Register_Routine (T, Test_Inversion'Access, "inversion replays the fixtures in f64 and f32");
      Register_Routine (T, Test_Inversion_Rules'Access, "inversion error value and input rules");
      Register_Routine (T, Test_Pileup'Access, "compound_poisson replays the fixtures in f64 and f32");
      Register_Routine (T, Test_Pileup_Rules'Access, "compound_poisson rules and uncertainty");
      Register_Routine (T, Test_Pulse'Access, "optimal_filter replays the fixtures in f64 and f32");
      Register_Routine (T, Test_Pulse_Rules'Access, "pulse filter rules and examples");
      Register_Routine (T, Test_Jet_Image'Access, "jet_image_filter replays the fixtures in f64 and f32");
      Register_Routine (T, Test_Jet_Rules'Access, "jet image and fox_wolfram_u rules");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Port");
   end Name;
end Port_Tests;
