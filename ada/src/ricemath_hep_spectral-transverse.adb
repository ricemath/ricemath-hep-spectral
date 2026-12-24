with Ricemath_Hep_Spectral.Float_Ops;

package body Ricemath_Hep_Spectral.Transverse
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);
   package D is new Ricemath_Hep_Spectral.Float_Ops (Long_Float);

   subtype F64 is Long_Float;

   Pi  : constant F64 := 3.141592653589793;
   Eps : constant F64 := F64'Epsilon;

   function Bessel (X : F64; Order : Natural) return F64;

   function Bessel (X : F64; Order : Natural) return F64 is
      --  J_order (X) for order 0 or 1: series below 12, asymptotic above.
      Term, Sum, Correction, Y, Next : F64;
      P, Q, Mu, Odd                  : F64;
      Pair                           : D.Pair;
   begin
      if X < 12.0 then
         Term := (if Order = 0 then 1.0 else X / 2.0);
         Sum := Term;
         Correction := 0.0;
         for K in 1 .. 79 loop
            Term := Term * (-0.25 * X * X / (F64 (K) * F64 (K + Order)));
            Y := Term - Correction;
            Next := Sum + Y;
            Correction := (Next - Sum) - Y;
            Sum := Next;
            exit when abs Term < Eps * abs Sum;
         end loop;
         return Sum;
      end if;
      Mu := 4.0 * F64 (Order * Order);
      P := 1.0;
      Q := 0.0;
      Term := 1.0;
      for K in 1 .. 79 loop
         Odd := F64 (2 * K - 1);
         Next := Term * (Mu - Odd * Odd) / (8.0 * F64 (K) * X);
         exit when abs Next > abs Term;
         Term := Next;
         case K mod 4 is
            when 0      =>
               P := P + Term;

            when 1      =>
               Q := Q + Term;

            when 2      =>
               P := P - Term;

            when others =>
               Q := Q - Term;
         end case;
         exit when abs Term < Eps;
      end loop;
      Pair := D.Sin_Cos (X - (F64 (Order) / 2.0 + 0.25) * Pi);
      return D.Sqrt (2.0 / (Pi * X)) * (P * Pair.Cos - Q * Pair.Sin);
   end Bessel;

   function Zero (K : Natural) return F64;

   function Zero (K : Natural) return F64 is
      --  The K-th zero of J_0, by Newton steps from the McMahon start.
      Beta : constant F64 := (F64 (K) - 0.25) * Pi;
      Z    : F64 :=
        Beta + 1.0 / (8.0 * Beta) - 31.0 / (384.0 * Beta * Beta * Beta);
   begin
      for Step in 1 .. 5 loop
         Z := Z + Bessel (Z, 0) / Bessel (Z, 1);
      end loop;
      return Z;
   end Zero;

   type Sums is record
      Value    : F64 := 0.0;
      Absolute : F64 := 0.0;
      Tail     : F64 := 0.0;
   end record;

   procedure Sum
     (F     : not null access function (B : Real) return Real;
      Q     : F64;
      H     : F64;
      Terms : Natural;
      Total : out Sums;
      Error : out Error_Value);

   procedure Sum
     (F     : not null access function (B : Real) return Real;
      Q     : F64;
      H     : F64;
      Terms : Natural;
      Total : out Sums;
      Error : out Error_Value)
   is
      Z, T, Sh, Ch, E, Th, Derivative, X, J1, Part : F64;
      B, Sample                                    : Real;
   begin
      Total := (others => 0.0);
      Error := (Kind => Ok);
      for K in 1 .. Terms loop
         Z := Zero (K);
         T := H * Z / Pi;
         --  Beyond this point tanh (pi sinh (t) / 2) rounds to one.
         exit when T > 3.2;
         Sh := 0.5 * (D.Exp (T) - D.Exp (-T));
         Ch := (D.Exp (T) + D.Exp (-T)) / 2.0;
         E := D.Exp (-Pi * Sh);
         Th := (1.0 - E) / (1.0 + E);
         Derivative := Th + T * 2.0 * Pi * Ch * E / ((1.0 + E) * (1.0 + E));
         X := Z * Th;
         B := Ops.From_F64 (X / Q);
         if not Ops.Is_Finite (B) then
            Error :=
              Invalid_Input_Error ("q", "nodes must fit the sample type");
            return;
         end if;
         if X <= 0.0 then
            Error := Invalid_Input_Error ("step", "nodes must be above zero");
            return;
         end if;
         Sample := F (B);
         if not Ops.Is_Finite (Sample) then
            Error := Invalid_Input_Error ("f", "must return finite values");
            return;
         end if;
         J1 := Bessel (Z, 1);
         Part :=
           2.0
           * Derivative
           / (Z * J1 * J1)
           * Bessel (X, 0)
           * (X / Q)
           * Ops.To_F64 (Sample)
           / Q;
         Total.Value := Total.Value + Part;
         Total.Absolute := Total.Absolute + abs Part;
         if K > Natural'Max (Terms, 8) - 8 then
            Total.Tail := Total.Tail + abs Part;
         end if;
      end loop;
   end Sum;

   function Transverse_Momentum
     (F     : not null access function (B : Real) return Real;
      Q     : Real;
      Step  : Real;
      Terms : Natural) return Kinds.Inverted_Result
   is
      Coarse, Fine : Sums;
      Error        : Error_Value;
      Value, Bound : Real;
      Result       : Kinds.Inverted_Result;
   begin
      Result.Item := (Value => 0.0, Error => 0.0);
      if not Ops.Is_Finite (Q) or else Q <= 0.0 then
         Result.Error :=
           Invalid_Input_Error ("q", "must be finite and above zero");
      elsif not Ops.Is_Finite (Step) or else Step <= 0.0 then
         Result.Error :=
           Invalid_Input_Error ("step", "must be finite and above zero");
      elsif Terms = 0 then
         Result.Error :=
           Invalid_Input_Error ("terms", "must be positive and fit u32");
      else
         Sum (F, Ops.To_F64 (Q), Ops.To_F64 (Step), Terms, Coarse, Error);
         if Error.Kind = Ok then
            Sum
              (F, Ops.To_F64 (Q), Ops.To_F64 (Step) / 2.0, Terms, Fine, Error);
         end if;
         Result.Error := Error;
         if Error.Kind = Ok then
            Value := Ops.From_F64 (Fine.Value);
            Bound :=
              Ops.From_F64
                (abs (Fine.Value - Coarse.Value)
                 + Fine.Tail
                 + 64.0 * Ops.To_F64 (Ops.Epsilon) * Fine.Absolute);
            if not Ops.Is_Finite (Value) or else not Ops.Is_Finite (Bound) then
               Result.Error := Overflow_Error ("transverse_momentum");
            else
               Result.Item := (Value => Value, Error => Bound);
            end if;
         end if;
      end if;
      return Result;
   end Transverse_Momentum;
end Ricemath_Hep_Spectral.Transverse;
