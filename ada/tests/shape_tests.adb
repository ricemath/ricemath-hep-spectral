with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Hep_Spectral.Event_Shapes;
with Ricemath_Hep_Spectral.Float_Ops;
with Ricemath_Hep_Spectral.Types;

package body Shape_Tests is
   use AUnit.Assertions;
   use Ricemath_Hep_Spectral;

   Path : constant String := "tests/fixtures/event_shapes.tsv";
   --  The gate runs the tests from the root of the repository.

   generic
      type Real is digits <>;
   procedure Check_Replay;

   procedure Check_Replay is
      package Kinds is new Types (Real);
      package Shapes is new Event_Shapes (Real, Kinds);
      package R is new Replay (Real);
      package Ops is new Float_Ops (Real);

      Item   : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      Bound  : constant Long_Float := 256.0 * Long_Float (Real'Epsilon);
      Worst  : Long_Float := 0.0;
      Thrust_Rows, Tensor_Rows, Ring_Rows : Natural := 0;

      function Vectors (Text : String) return Kinds.Momentum_List is
         Words : constant Fixture_Reader.String_Vectors.Vector :=
           Fixture_Reader.Split (Text, ',');
         Count : constant Natural := Natural (Words.Length) / 3;
         Result : Kinds.Momentum_List (1 .. Count);
      begin
         for I in Result'Range loop
            for K in 1 .. 3 loop
               Result (I) (K) :=
                 Ops.From_F64
                   (Fixture_Reader.Parse_Float (Words (3 * (I - 1) + K - 1)));
            end loop;
         end loop;
         return Result;
      end Vectors;
   begin
      for Row of Item.Rows loop
         if Row.Fields (2) /= "" then
            declare
               Args : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ';');
               M : constant Kinds.Momentum_List := Vectors (Args (0));
               T : Shapes.Thrust_Value;
               S : Shapes.Sphericity_Value;
               L : Shapes.Linear_Tensor_Value;
               D : Real;
               Work : Kinds.Real_List (1 .. Shapes.Event_Isotropy_Work_Len (M'Length));
               Error : Error_Value;
            begin
               if Row.Fields (0) = "thrust" then
                  Shapes.Thrust (M, T, Error);
               elsif Row.Fields (0) = "tensors" then
                  Shapes.Sphericity (M, S, Error);
                  Assert (R.Kind_Matches (Row.Fields (2), Error), "sphericity error row");
                  Shapes.Linear_Tensor (M, L, Error);
               else
                  Shapes.Event_Isotropy
                    (M, Natural (Long_Float'Rounding (Fixture_Reader.Parse_Float (Args (1)))),
                     Shapes.Arc, Work, D, Error);
               end if;
               Assert (R.Kind_Matches (Row.Fields (2), Error), "shape error row");
            end;
         elsif Row.Fields (0) = "thrust" then
            Thrust_Rows := Thrust_Rows + 1;
            declare
               Result : Shapes.Thrust_Value;
               Error  : Error_Value;
            begin
               Shapes.Thrust (Vectors (Row.Fields (1)), Result, Error);
               Assert (Error.Kind = Ok, "thrust: no error");
               Assert
                 (R.Compare
                    ([Ops.To_F64 (Result.Thrust),
                      Ops.To_F64 (Result.Major),
                      Ops.To_F64 (Result.Minor)],
                     Row.Fields (3), Bound, Worst),
                  "thrust row at line " & Image (Row.Line));
            end;
         elsif Row.Fields (0) = "tensors" then
            Tensor_Rows := Tensor_Rows + 1;
            declare
               M : constant Kinds.Momentum_List := Vectors (Row.Fields (1));
               S : Shapes.Sphericity_Value;
               L : Shapes.Linear_Tensor_Value;
               Error : Error_Value;
            begin
               Shapes.Sphericity (M, S, Error);
               Assert (Error.Kind = Ok, "sphericity: no error");
               Shapes.Linear_Tensor (M, L, Error);
               Assert (Error.Kind = Ok, "linear tensor: no error");
               Assert
                 (R.Compare
                    ([Ops.To_F64 (S.Sphericity), Ops.To_F64 (S.Aplanarity),
                      Ops.To_F64 (L.C), Ops.To_F64 (L.D),
                      Ops.To_F64 (S.Eigenvalues (1)),
                      Ops.To_F64 (S.Eigenvalues (2)),
                      Ops.To_F64 (S.Eigenvalues (3)),
                      Ops.To_F64 (L.Eigenvalues (1)),
                      Ops.To_F64 (L.Eigenvalues (2)),
                      Ops.To_F64 (L.Eigenvalues (3))],
                     Row.Fields (3), Bound, Worst),
                  "tensors row at line " & Image (Row.Line));
            end;
         elsif Row.Fields (0) = "event_isotropy" then
            Ring_Rows := Ring_Rows + 1;
            declare
               Args  : constant Fixture_Reader.String_Vectors.Vector :=
                 Fixture_Reader.Split (Row.Fields (1), ';');
               M     : constant Kinds.Momentum_List := Vectors (Args (0));
               Work  : Kinds.Real_List
                 (1 .. Shapes.Event_Isotropy_Work_Len (M'Length));
               D     : Real;
               Error : Error_Value;
            begin
               Shapes.Event_Isotropy
                 (M, Natural (Long_Float'Rounding (Fixture_Reader.Parse_Float (Args (1)))),
                  Shapes.Arc, Work, D, Error);
               Assert (Error.Kind = Ok, "isotropy: no error");
               Assert
                 (R.Compare
                    ([Ops.To_F64 (D)], Row.Fields (3), 4.0 * Bound, Worst),
                  "isotropy row at line " & Image (Row.Line));
            end;
         end if;
      end loop;
      Assert (Thrust_Rows >= 2 and then Tensor_Rows >= 2 and then Ring_Rows >= 2,
              "every function has fixture rows");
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
   procedure Check_Inputs;

   procedure Check_Inputs is
      package Kinds is new Types (Real);
      package Shapes is new Event_Shapes (Real, Kinds);

      T     : Shapes.Thrust_Value;
      S     : Shapes.Sphericity_Value;
      Std   : Real;
      Pair  : Shapes.Real_Pair;
      D     : Real;
      Error : Error_Value;
      Zero  : constant Kinds.Vector3 := [others => 0.0];
      Two   : constant Kinds.Momentum_List :=
        [[1.0, 2.0, 3.0], [-2.0, 1.0, 0.5]];
      Many  : Kinds.Momentum_List (1 .. 25) := [others => [1.0, 2.0, 2.0]];
      Work4 : Kinds.Real_List (1 .. 4);
      Work3 : Kinds.Real_List (1 .. 3);
   begin
      Shapes.Thrust (Kinds.Momentum_List'(1 .. 0 => Zero), T, Error);
      Assert (Error.Kind = Length, "no momenta is a length error");
      Shapes.Sphericity ([Zero], S, Error);
      Assert (Error.Kind = Invalid_Input, "all zero momenta");
      for I in Many'Range loop
         Many (I) (2) := Real (I);
      end loop;
      Shapes.Thrust (Many, T, Error);
      Assert (Error.Kind = Invalid_Input, "25 particles are refused");
      Shapes.Event_Isotropy (Two, 0, Shapes.Arc, Work4, D, Error);
      Assert (Error.Kind = Invalid_Input, "0 ring points are refused");
      Shapes.Event_Isotropy (Two, 4, Shapes.Arc, Work3, D, Error);
      Assert (Error.Kind = Length, "a short work slice");
      Shapes.Thrust_U (Two, Two (1 .. 1), T, Std, Error);
      Assert (Error.Kind = Length, "std_dev of another length");
      Shapes.Sphericity_U (Two, [Zero, [-1.0, 0.0, 0.0]], S, Pair, Error);
      Assert (Error.Kind = Invalid_Input, "a negative std_dev");
      Shapes.Thrust ([[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]], T, Error);
      Assert
        (Error.Kind = Ok and then T.Thrust = 1.0 and then T.Major = 0.0,
         "two opposite particles give thrust 1");
   end Check_Inputs;

   procedure Check_Inputs_Float is new Check_Inputs (Float);
   procedure Check_Inputs_Long is new Check_Inputs (Long_Float);

   procedure Test_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Inputs_Float;
      Check_Inputs_Long;
   end Test_Inputs;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "event shapes replay the fixtures in f64 and f32");
      Register_Routine (T, Test_Inputs'Access, "event shapes input rules");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Event shapes");
   end Name;
end Shape_Tests;
