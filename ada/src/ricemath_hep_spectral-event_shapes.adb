with Interfaces;
with Ada.Numerics;
with Ricemath_Hep_Spectral.Float_Ops;

package body Ricemath_Hep_Spectral.Event_Shapes
  with SPARK_Mode => Off
is
   use type Interfaces.Unsigned_32;

   package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);

   subtype Vector3 is Kinds.Vector3;
   type Matrix is array (1 .. 3) of Vector3;
   type Eigen_Pair is record
      Value  : Real;
      Vector : Vector3;
   end record;
   type Eigen_List is array (1 .. 3) of Eigen_Pair;

   Zero3 : constant Vector3 := [others => 0.0];

   function Dot (A, B : Vector3) return Real
   is (A (1) * B (1) + A (2) * B (2) + A (3) * B (3));

   function Add (A, B : Vector3) return Vector3
   is ([A (1) + B (1), A (2) + B (2), A (3) + B (3)]);

   function Scale (A : Vector3; K : Real) return Vector3
   is ([A (1) * K, A (2) * K, A (3) * K]);

   function Cross (A, B : Vector3) return Vector3
   is ([A (2) * B (3) - A (3) * B (2),
        A (3) * B (1) - A (1) * B (3),
        A (1) * B (2) - A (2) * B (1)]);

   function Length_Of (A : Vector3) return Real
   is (Ops.Hypot (Ops.Hypot (A (1), A (2)), A (3)));

   function Abs_Of (X : Real) return Real
   is (if X < 0.0 then -X else X);

   procedure Unit_Of
     (Momenta : Kinds.Momentum_List; Unit : out Real; Error : out Error_Value);

   procedure Unit_Of
     (Momenta : Kinds.Momentum_List; Unit : out Real; Error : out Error_Value)
   is
      Top : Real := 0.0;
   begin
      Unit := 1.0;
      Error := (Kind => Ok);
      if Momenta'Length = 0 then
         Error := Length_Error ("momenta", 1, 0);
         return;
      end if;
      for P of Momenta loop
         for X of P loop
            if not Ops.Is_Finite (X) then
               Error :=
                 Invalid_Input_Error
                   ("momenta", "must be finite and not all zero");
               return;
            end if;
            if Abs_Of (X) > Top then
               Top := Abs_Of (X);
            end if;
         end loop;
      end loop;
      if Top > 0.0 then
         Unit := Top;
      else
         Error :=
           Invalid_Input_Error ("momenta", "must be finite and not all zero");
      end if;
   end Unit_Of;

   procedure Check_Deviations
     (Momenta, Std_Dev : Kinds.Momentum_List; Error : out Error_Value);

   procedure Check_Deviations
     (Momenta, Std_Dev : Kinds.Momentum_List; Error : out Error_Value) is
   begin
      Error := (Kind => Ok);
      if Std_Dev'Length /= Momenta'Length then
         Error := Length_Error ("std_dev", Momenta'Length, Std_Dev'Length);
         return;
      end if;
      for S of Std_Dev loop
         for X of S loop
            if not (Ops.Is_Finite (X) and then X >= 0.0) then
               Error :=
                 Invalid_Input_Error
                   ("std_dev", "must be finite and not negative");
               return;
            end if;
         end loop;
      end loop;
   end Check_Deviations;

   function Scaled
     (Momenta : Kinds.Momentum_List; Unit : Real) return Kinds.Momentum_List;

   function Scaled
     (Momenta : Kinds.Momentum_List; Unit : Real) return Kinds.Momentum_List
   is
      Result : Kinds.Momentum_List (1 .. Momenta'Length);
   begin
      for J in Result'Range loop
         Result (J) := Scale (Momenta (Momenta'First + J - 1), 1.0 / Unit);
      end loop;
      return Result;
   end Scaled;

   ---------------------------------------------------------------- Thrust

   function Best_Signs (V : Kinds.Momentum_List) return Interfaces.Unsigned_32;

   function Best_Signs (V : Kinds.Momentum_List) return Interfaces.Unsigned_32
   is
      N         : constant Natural := V'Length;
      Sum       : Vector3 := Zero3;
      Best      : Real;
      Best_Mask : Interfaces.Unsigned_32 := 0;
      Mask      : Interfaces.Unsigned_32 := 0;
      Steps     : constant Interfaces.Unsigned_32 :=
        (if N = 0 then 1 else Interfaces.Shift_Left (1, N - 1));
      J         : Natural;
      Size      : Real;
   begin
      for P of V loop
         Sum := Add (Sum, P);
      end loop;
      Best := Dot (Sum, Sum);
      for Step in 1 .. Steps - 1 loop
         J := 0;
         while (Interfaces.Shift_Right (Step, J) and 1) = 0 loop
            J := J + 1;
         end loop;
         Sum :=
           Add
             (Sum,
              Scale
                (V (V'First + J),
                 (if (Interfaces.Shift_Right (Mask, J) and 1) = 1
                  then 2.0
                  else -2.0)));
         Mask := Mask xor Interfaces.Shift_Left (1, J);
         Size := Dot (Sum, Sum);
         if Size > Best then
            Best := Size;
            Best_Mask := Mask;
         end if;
      end loop;
      return Best_Mask;
   end Best_Signs;

   function Signed_Sum
     (V : Kinds.Momentum_List; Mask : Interfaces.Unsigned_32) return Vector3;

   function Signed_Sum
     (V : Kinds.Momentum_List; Mask : Interfaces.Unsigned_32) return Vector3
   is
      Sum : Vector3 := Zero3;
   begin
      for J in 0 .. V'Length - 1 loop
         Sum :=
           Add
             (Sum,
              Scale
                (V (V'First + J),
                 (if J < 32
                    and then (Interfaces.Shift_Right (Mask, J) and 1) = 1
                  then -1.0
                  else 1.0)));
      end loop;
      return Sum;
   end Signed_Sum;

   function Unit_Vector (A : Vector3; Found : out Boolean) return Vector3;

   function Unit_Vector (A : Vector3; Found : out Boolean) return Vector3 is
      Size : constant Real := Length_Of (A);
   begin
      Found := Size > 0.0;
      return (if Found then Scale (A, 1.0 / Size) else Zero3);
   end Unit_Vector;

   function Perpendicular (A : Vector3) return Vector3;

   function Perpendicular (A : Vector3) return Vector3 is
      Helper : constant Vector3 :=
        (if Abs_Of (A (1)) <= Abs_Of (A (2))
           and then Abs_Of (A (1)) <= Abs_Of (A (3))
         then [1.0, 0.0, 0.0]
         elsif Abs_Of (A (2)) <= Abs_Of (A (3))
         then [0.0, 1.0, 0.0]
         else [0.0, 0.0, 1.0]);
      Found  : Boolean;
      Result : constant Vector3 := Unit_Vector (Cross (A, Helper), Found);
   begin
      return (if Found then Result else [1.0, 0.0, 0.0]);
   end Perpendicular;

   procedure Search
     (Momenta : Kinds.Momentum_List;
      Result  : out Thrust_Value;
      Mask    : out Interfaces.Unsigned_32;
      Total   : out Real;
      Unit    : out Real;
      Error   : out Error_Value);

   procedure Search
     (Momenta : Kinds.Momentum_List;
      Result  : out Thrust_Value;
      Mask    : out Interfaces.Unsigned_32;
      Total   : out Real;
      Unit    : out Real;
      Error   : out Error_Value)
   is
      Found : Boolean;
   begin
      Result := (Thrust | Major | Minor => 0.0, others => Zero3);
      Mask := 0;
      Total := 1.0;
      Unit_Of (Momenta, Unit, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      if Momenta'Length > Max_Thrust_Particles then
         Error :=
           Invalid_Input_Error ("momenta", "has more than 24 particles");
         return;
      end if;
      declare
         N         : constant Natural := Momenta'Length;
         P         : constant Kinds.Momentum_List := Scaled (Momenta, Unit);
         Flat      : Kinds.Momentum_List (1 .. N);
         Axis      : Vector3;
         Major     : Vector3;
         Minor     : Vector3;
         Sum       : Vector3;
         Sum_M     : Vector3;
         Mask_M    : Interfaces.Unsigned_32;
         Minor_Sum : Real := 0.0;
      begin
         Total := 0.0;
         for Q of P loop
            Total := Total + Length_Of (Q);
         end loop;
         Mask := Best_Signs (P);
         Sum := Signed_Sum (P, Mask);
         Axis := Unit_Vector (Sum, Found);
         if not Found then
            Axis := [0.0, 0.0, 1.0];
         end if;
         for J in P'Range loop
            Flat (J) := Add (P (J), Scale (Axis, -Dot (P (J), Axis)));
         end loop;
         Mask_M := Best_Signs (Flat);
         Sum_M := Signed_Sum (Flat, Mask_M);
         Major := Unit_Vector (Sum_M, Found);
         if not Found then
            Major := Perpendicular (Axis);
         end if;
         Minor := Cross (Axis, Major);
         for Q of P loop
            Minor_Sum := Minor_Sum + Abs_Of (Dot (Q, Minor));
         end loop;
         Result :=
           (Thrust     => Length_Of (Sum) / Total,
            Axis       => Axis,
            Major      => Length_Of (Sum_M) / Total,
            Major_Axis => Major,
            Minor      => Minor_Sum / Total,
            Minor_Axis => Minor);
      end;
   end Search;

   procedure Thrust
     (Momenta : Kinds.Momentum_List;
      Result  : out Thrust_Value;
      Error   : out Error_Value)
   is
      Mask  : Interfaces.Unsigned_32;
      Total : Real;
      Unit  : Real;
   begin
      Search (Momenta, Result, Mask, Total, Unit, Error);
   end Thrust;

   procedure Thrust_U
     (Momenta : Kinds.Momentum_List;
      Std_Dev : Kinds.Momentum_List;
      Result  : out Thrust_Value;
      Std     : out Real;
      Error   : out Error_Value)
   is
      Mask     : Interfaces.Unsigned_32;
      Total    : Real;
      Unit     : Real;
      Variance : Real := 0.0;
   begin
      Std := 0.0;
      Result := (Thrust | Major | Minor => 0.0, others => Zero3);
      Check_Deviations (Momenta, Std_Dev, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      Search (Momenta, Result, Mask, Total, Unit, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      for J in 0 .. Momenta'Length - 1 loop
         declare
            P      : constant Vector3 :=
              Scale (Momenta (Momenta'First + J), 1.0 / Unit);
            S      : constant Vector3 := Std_Dev (Std_Dev'First + J);
            Sign   : constant Real :=
              (if J < 32 and then (Interfaces.Shift_Right (Mask, J) and 1) = 1
               then -1.0
               else 1.0);
            Size   : constant Real := Length_Of (P);
            Toward : constant Vector3 :=
              (if Size > 0.0 then Scale (P, Result.Thrust / Size) else Zero3);
            G      : constant Vector3 :=
              Scale
                (Add (Scale (Result.Axis, Sign), Scale (Toward, -1.0)),
                 1.0 / Total);
            Parts  : constant Vector3 :=
              [G (1) * S (1) / Unit,
               G (2) * S (2) / Unit,
               G (3) * S (3) / Unit];
         begin
            Variance := Variance + Dot (Parts, Parts);
         end;
      end loop;
      Std := Ops.Sqrt (Variance);
   end Thrust_U;

   -------------------------------------------------------------- Tensors

   function Mix
     (C : Real; First : Vector3; S : Real; Second : Vector3) return Vector3
   is (Add (Scale (First, C), Scale (Second, S)));

   function Jacobi (Start : Matrix) return Eigen_List;

   function Jacobi (Start : Matrix) return Eigen_List is
      A : Matrix := Start;
      V : Matrix := [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
      E : Eigen_List;

      procedure Rotate (P, Q : Positive);

      procedure Rotate (P, Q : Positive) is
         Apq   : constant Real := A (P) (Q);
         Theta : Real;
         Sign  : Real;
         T     : Real;
         C     : Real;
         S     : Real;
         X, Y  : Real;
      begin
         if Apq = 0.0 then
            return;
         end if;
         Theta := (A (Q) (Q) - A (P) (P)) / (Apq + Apq);
         Sign := (if Theta < 0.0 then -1.0 else 1.0);
         T := Sign / (Abs_Of (Theta) + Ops.Sqrt (Theta * Theta + 1.0));
         C := 1.0 / Ops.Sqrt (T * T + 1.0);
         S := T * C;
         for Row in A'Range loop
            X := A (Row) (P);
            Y := A (Row) (Q);
            A (Row) (P) := C * X - S * Y;
            A (Row) (Q) := S * X + C * Y;
         end loop;
         declare
            Rp : constant Vector3 := A (P);
            Rq : constant Vector3 := A (Q);
            Vp : constant Vector3 := V (P);
            Vq : constant Vector3 := V (Q);
         begin
            A (P) := Mix (C, Rp, -S, Rq);
            A (Q) := Mix (C, Rq, S, Rp);
            V (P) := Mix (C, Vp, -S, Vq);
            V (Q) := Mix (C, Vq, S, Vp);
         end;
      end Rotate;

      procedure Swap (I, J : Positive);

      procedure Swap (I, J : Positive) is
         Hold : constant Eigen_Pair := E (I);
      begin
         E (I) := E (J);
         E (J) := Hold;
      end Swap;
   begin
      for Sweep in 1 .. 16 loop
         Rotate (1, 2);
         Rotate (1, 3);
         Rotate (2, 3);
      end loop;
      E := [(A (1) (1), V (1)), (A (2) (2), V (2)), (A (3) (3), V (3))];
      if E (1).Value < E (2).Value then
         Swap (1, 2);
      end if;
      if E (2).Value < E (3).Value then
         Swap (2, 3);
      end if;
      if E (1).Value < E (2).Value then
         Swap (1, 2);
      end if;
      return E;
   end Jacobi;

   --  Weight of one momentum: 1 / quad (sphericity) or 1 / (|p| total).
   function Tensor
     (P : Kinds.Momentum_List; Linear : Boolean; Norm : Real) return Matrix;

   function Tensor
     (P : Kinds.Momentum_List; Linear : Boolean; Norm : Real) return Matrix
   is
      M    : Matrix := [others => Zero3];
      W    : Real;
      Size : Real;
      WP   : Vector3;
   begin
      for Q of P loop
         if Linear then
            Size := Length_Of (Q);
            W := (if Size > 0.0 then 1.0 / (Size * Norm) else 0.0);
         else
            W := 1.0 / Norm;
         end if;
         WP := Scale (Q, W);
         for Row in 1 .. 3 loop
            M (Row) := Add (M (Row), Scale (Q, WP (Row)));
         end loop;
      end loop;
      return M;
   end Tensor;

   procedure Sphere_Eigen
     (Momenta : Kinds.Momentum_List;
      E       : out Eigen_List;
      Quad    : out Real;
      Unit    : out Real;
      Error   : out Error_Value);

   procedure Sphere_Eigen
     (Momenta : Kinds.Momentum_List;
      E       : out Eigen_List;
      Quad    : out Real;
      Unit    : out Real;
      Error   : out Error_Value) is
   begin
      E := [others => (0.0, Zero3)];
      Quad := 1.0;
      Unit_Of (Momenta, Unit, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      declare
         P : constant Kinds.Momentum_List := Scaled (Momenta, Unit);
      begin
         Quad := 0.0;
         for Q of P loop
            Quad := Quad + Dot (Q, Q);
         end loop;
         E := Jacobi (Tensor (P, False, Quad));
      end;
   end Sphere_Eigen;

   procedure Linear_Eigen
     (Momenta : Kinds.Momentum_List;
      E       : out Eigen_List;
      Total   : out Real;
      Unit    : out Real;
      Error   : out Error_Value);

   procedure Linear_Eigen
     (Momenta : Kinds.Momentum_List;
      E       : out Eigen_List;
      Total   : out Real;
      Unit    : out Real;
      Error   : out Error_Value) is
   begin
      E := [others => (0.0, Zero3)];
      Total := 1.0;
      Unit_Of (Momenta, Unit, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      declare
         P : constant Kinds.Momentum_List := Scaled (Momenta, Unit);
      begin
         Total := 0.0;
         for Q of P loop
            Total := Total + Length_Of (Q);
         end loop;
         E := Jacobi (Tensor (P, True, Total));
      end;
   end Linear_Eigen;

   function Sphericity_Of (E : Eigen_List) return Sphericity_Value;

   function Sphericity_Of (E : Eigen_List) return Sphericity_Value is
      Half  : constant Real := 1.5;
      Floor : constant Real :=
        (if E (3).Value > 0.0 then E (3).Value else 0.0);
   begin
      return
        (Sphericity  => Half * (E (2).Value + E (3).Value),
         Aplanarity  => Half * Floor,
         Eigenvalues => [E (1).Value, E (2).Value, E (3).Value]);
   end Sphericity_Of;

   function Linear_Of (E : Eigen_List) return Linear_Tensor_Value;

   function Linear_Of (E : Eigen_List) return Linear_Tensor_Value is
      A : constant Real := E (1).Value;
      B : constant Real := E (2).Value;
      C : constant Real := E (3).Value;
   begin
      return
        (C           => 3.0 * (A * B + A * C + B * C),
         D           => 27.0 * A * B * C,
         Eigenvalues => [A, B, C]);
   end Linear_Of;

   procedure Sphericity
     (Momenta : Kinds.Momentum_List;
      Result  : out Sphericity_Value;
      Error   : out Error_Value)
   is
      E          : Eigen_List;
      Quad, Unit : Real;
   begin
      Sphere_Eigen (Momenta, E, Quad, Unit, Error);
      Result := Sphericity_Of (E);
   end Sphericity;

   procedure Sphericity_U
     (Momenta : Kinds.Momentum_List;
      Std_Dev : Kinds.Momentum_List;
      Result  : out Sphericity_Value;
      Std     : out Real_Pair;
      Error   : out Error_Value)
   is
      E          : Eigen_List;
      Quad, Unit : Real;
      Var_S      : Real := 0.0;
      Var_A      : Real := 0.0;
      Half       : constant Real := 1.5;
   begin
      Std := [0.0, 0.0];
      Result := Sphericity_Of ([others => (0.0, Zero3)]);
      Check_Deviations (Momenta, Std_Dev, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      Sphere_Eigen (Momenta, E, Quad, Unit, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      for J in 0 .. Momenta'Length - 1 loop
         declare
            P : constant Vector3 :=
              Scale (Momenta (Momenta'First + J), 1.0 / Unit);
            S : constant Vector3 := Std_Dev (Std_Dev'First + J);

            function Part (K : Positive) return Real;

            function Part (K : Positive) return Real is
               V : constant Vector3 := E (K).Vector;
               G : constant Vector3 :=
                 Scale
                   (Add (Scale (V, Dot (V, P)), Scale (P, -E (K).Value)),
                    2.0 / Quad);
               X : constant Vector3 :=
                 [G (1) * S (1), G (2) * S (2), G (3) * S (3)];
            begin
               return Half * Half * Dot (X, X) / (Unit * Unit);
            end Part;
         begin
            Var_S := Var_S + Part (1);
            Var_A := Var_A + Part (3);
         end;
      end loop;
      Result := Sphericity_Of (E);
      Std := [Ops.Sqrt (Var_S), Ops.Sqrt (Var_A)];
   end Sphericity_U;

   procedure Linear_Tensor
     (Momenta : Kinds.Momentum_List;
      Result  : out Linear_Tensor_Value;
      Error   : out Error_Value)
   is
      E           : Eigen_List;
      Total, Unit : Real;
   begin
      Linear_Eigen (Momenta, E, Total, Unit, Error);
      Result := Linear_Of (E);
   end Linear_Tensor;

   procedure Linear_Tensor_U
     (Momenta : Kinds.Momentum_List;
      Std_Dev : Kinds.Momentum_List;
      Result  : out Linear_Tensor_Value;
      Std     : out Real_Pair;
      Error   : out Error_Value)
   is
      E           : Eigen_List;
      Total, Unit : Real;
      Var_C       : Real := 0.0;
      Var_D       : Real := 0.0;
      A, B, C     : Real;
      DC, DD      : Vector3;
   begin
      Std := [0.0, 0.0];
      Result := Linear_Of ([others => (0.0, Zero3)]);
      Check_Deviations (Momenta, Std_Dev, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      Linear_Eigen (Momenta, E, Total, Unit, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      Result := Linear_Of (E);
      A := E (1).Value;
      B := E (2).Value;
      C := E (3).Value;
      DC := [3.0 * (B + C), 3.0 * (A + C), 3.0 * (A + B)];
      DD := [27.0 * B * C, 27.0 * A * C, 27.0 * A * B];
      for J in 0 .. Momenta'Length - 1 loop
         declare
            P      : constant Vector3 :=
              Scale (Momenta (Momenta'First + J), 1.0 / Unit);
            S      : constant Vector3 := Std_Dev (Std_Dev'First + J);
            Size   : constant Real := Length_Of (P);
            GC, GD : Vector3 := Zero3;
            G      : Vector3;

            function Part (V : Vector3) return Real;

            function Part (V : Vector3) return Real is
               X : constant Vector3 :=
                 [V (1) * S (1), V (2) * S (2), V (3) * S (3)];
            begin
               return Dot (X, X) / (Unit * Unit);
            end Part;
         begin
            if Size > 0.0 then
               for K in 1 .. 3 loop
                  declare
                     Vp     : constant Real := Dot (E (K).Vector, P);
                     First  : constant Vector3 :=
                       Scale (E (K).Vector, 2.0 * Vp / Size);
                     Second : constant Vector3 :=
                       Scale
                         (P,
                          -(Vp * Vp) / (Size * Size * Size)
                          - E (K).Value / Size);
                  begin
                     G := Scale (Add (First, Second), 1.0 / Total);
                     GC := Add (GC, Scale (G, DC (K)));
                     GD := Add (GD, Scale (G, DD (K)));
                  end;
               end loop;
               Var_C := Var_C + Part (GC);
               Var_D := Var_D + Part (GD);
            end if;
         end;
      end loop;
      Std := [Ops.Sqrt (Var_C), Ops.Sqrt (Var_D)];
   end Linear_Tensor_U;

   ------------------------------------------------------------- Isotropy

   type Sweep_Mode is (Count_Below, Distance);

   --  The two sums of the Rust sweep: Level is the median guess (Count_Below)
   --  or the shift c (Distance).
   function Sweep
     (Work  : Kinds.Real_List;
      N     : Natural;
      Count : Natural;
      Ring  : Natural;
      Mode  : Sweep_Mode;
      Level : Real) return Real;

   function Sweep
     (Work  : Kinds.Real_List;
      N     : Natural;
      Count : Natural;
      Ring  : Natural;
      Mode  : Sweep_Mode;
      Level : Real) return Real
   is
      Two_Pi   : constant Real := Ops.From_F64 (2.0 * Ada.Numerics.Pi);
      M        : constant Real := Real (Ring);
      Position : Real := 0.0;
      Passed   : Real := 0.0;
      Value    : Real := 0.0;
      Sum      : Real := 0.0;
      K        : Natural := 0;
      I        : Natural := 0;
      Event    : Real := 0.0;
      Point    : Real := 0.0;
      Next     : Real;
      Is_Event : Boolean;
      Has_E    : Boolean;
      Has_P    : Boolean;
   begin
      loop
         Has_E := I < Count;
         Has_P := K < Ring;
         if Has_E then
            Event := Work (Work'First + I);
         end if;
         if Has_P then
            Point := Two_Pi * Real (K) / M;
         end if;
         if Has_E and then Has_P then
            Is_Event := Event <= Point;
            Next := (if Is_Event then Event else Point);
         elsif Has_P then
            Is_Event := False;
            Next := Point;
         elsif Has_E then
            Is_Event := True;
            Next := Event;
         else
            Is_Event := False;
            Next := Two_Pi;
         end if;
         if Next > Position then
            case Mode is
               when Count_Below =>
                  if Value < Level then
                     Sum := Sum + (Next - Position);
                  end if;

               when Distance    =>
                  Sum := Sum + (Next - Position) * Abs_Of (Value - Level);
            end case;
            Position := Next;
         end if;
         exit when not Has_E and then not Has_P;
         if Is_Event then
            Passed := Passed + Work (Work'First + N + I);
            I := I + 1;
         else
            K := K + 1;
         end if;
         Value := Passed - Real (K) / M;
      end loop;
      return Sum;
   end Sweep;

   procedure Event_Isotropy
     (Momenta     : Kinds.Momentum_List;
      Ring_Points : Natural;
      Metric      : Ring_Metric;
      Work        : in out Kinds.Real_List;
      Result      : out Real;
      Error       : out Error_Value)
   is
      pragma Unreferenced (Metric);
      N      : constant Natural := Momenta'Length;
      Need   : constant Natural := Event_Isotropy_Work_Len (N);
      Unit   : Real;
      Top    : Real := 0.0;
      Count  : Natural := 0;
      Sum    : Real := 0.0;
      W      : Real;
      Phi    : Real;
      Two_Pi : constant Real := Ops.From_F64 (2.0 * Ada.Numerics.Pi);
      Low    : Real := -1.0;
      High   : Real := 1.0;
      Mid    : Real;
      C      : Real;
   begin
      Result := 0.0;
      Unit_Of (Momenta, Unit, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      if Ring_Points < 1 or else Ring_Points > Max_Ring_Points then
         Error :=
           Invalid_Input_Error ("ring_points", "must be from 1 to 65536");
         return;
      end if;
      if Work'Length < Need then
         Error := Length_Error ("work", Need, Work'Length);
         return;
      end if;
      for P of Momenta loop
         if Ops.Hypot (P (1), P (2)) > Top then
            Top := Ops.Hypot (P (1), P (2));
         end if;
      end loop;
      if Top <= 0.0 then
         Error :=
           Invalid_Input_Error
             ("momenta", "need a transverse momentum that is not 0");
         return;
      end if;
      for P of Momenta loop
         W := Ops.Hypot (P (1), P (2)) / Top;
         if W > 0.0 then
            Phi := Ops.Atan2 (P (2), P (1));
            if Phi < 0.0 then
               Phi := Phi + Two_Pi;
            end if;
            Work (Work'First + Count) := Phi;
            Work (Work'First + N + Count) := W;
            Sum := Sum + W;
            declare
               J    : Natural := Count;
               Hold : Real;
            begin
               while J > 0
                 and then Work (Work'First + J - 1) > Work (Work'First + J)
               loop
                  Hold := Work (Work'First + J - 1);
                  Work (Work'First + J - 1) := Work (Work'First + J);
                  Work (Work'First + J) := Hold;
                  Hold := Work (Work'First + N + J - 1);
                  Work (Work'First + N + J - 1) := Work (Work'First + N + J);
                  Work (Work'First + N + J) := Hold;
                  J := J - 1;
               end loop;
            end;
            Count := Count + 1;
         end if;
      end loop;
      for J in 0 .. Count - 1 loop
         Work (Work'First + N + J) := Work (Work'First + N + J) / Sum;
      end loop;
      for Step in 1 .. 60 loop
         Mid := (Low + High) / 2.0;
         if Sweep (Work, N, Count, Ring_Points, Count_Below, Mid)
           < Ops.From_F64 (Ada.Numerics.Pi)
         then
            Low := Mid;
         else
            High := Mid;
         end if;
      end loop;
      C := (Low + High) / 2.0;
      Result := Sweep (Work, N, Count, Ring_Points, Distance, C);
   end Event_Isotropy;
end Ricemath_Hep_Spectral.Event_Shapes;
