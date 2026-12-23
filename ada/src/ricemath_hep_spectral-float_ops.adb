package body Ricemath_Hep_Spectral.Float_Ops
  with SPARK_Mode => Off
is

   function Epsilon return Real
   is (Real'Epsilon);

   function From_F64 (Value : Long_Float) return Real
   is (Real (Value));

   function To_F64 (Value : Real) return Long_Float
   is (Long_Float (Value));

   function Is_Finite (Value : Real) return Boolean
   is (Value = Value and then abs Value <= Real'Last);

   function Round (Value : Real) return Real
   is (Real'Rounding (Value));

   function Sqrt (Value : Real) return Real is
   begin
      if Value <= 0.0 then
         return 0.0;  --  Callers check the argument first.

      end if;
      return Elementary.Sqrt (Value);
   end Sqrt;

   function Cos (Value : Real) return Real
   is (Elementary.Cos (Value));

   function Ln (Value : Real) return Real is
   begin
      if Value <= 0.0 then
         return -Real'Last;  --  Callers check the argument first.

      end if;
      return Elementary.Log (Value);
   end Ln;

   function Exp (Value : Real) return Real
   is (Elementary.Exp (Value));

   function Sin_Cos (Value : Real) return Pair
   is (Sin => Elementary.Sin (Value), Cos => Elementary.Cos (Value));

   function Atan2 (Y, X : Real) return Real is
   begin
      if X = 0.0 and then Y = 0.0 then
         return 0.0;
      end if;
      return Elementary.Arctan (Y, X);
   end Atan2;

   function Hypot (X, Y : Real) return Real is
      Big   : constant Real := Real'Max (abs X, abs Y);
      Small : constant Real := Real'Min (abs X, abs Y);
      Ratio : Real;
   begin
      if Big = 0.0 then
         return 0.0;
      end if;
      Ratio := Small / Big;
      return Big * Elementary.Sqrt (1.0 + Ratio * Ratio);
   end Hypot;
end Ricemath_Hep_Spectral.Float_Ops;
