--  The float helpers that the functions use: the methods of the Rust Float
--  trait (src/float.rs). Math functions come from the Ada standard library.

with Ada.Numerics.Generic_Elementary_Functions;

generic
   type Real is digits <>;
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Float_Ops with SPARK_Mode => Off is
   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);

   type Pair is record
      Sin : Real;
      Cos : Real;
   end record;

   function Epsilon return Real;
   --  The machine epsilon (Rust Float::EPSILON).

   function From_F64 (Value : Long_Float) return Real;
   --  The value nearest to Value (Rust Float::from_f64).

   function To_F64 (Value : Real) return Long_Float;
   --  The value as Long_Float (Rust Float::to_f64).

   function Is_Finite (Value : Real) return Boolean;
   --  True when the value is neither infinite nor NaN.

   function Round (Value : Real) return Real;
   --  The nearest integer, a tie away from 0.

   function Sqrt (Value : Real) return Real;
   function Cos (Value : Real) return Real;
   function Ln (Value : Real) return Real;
   function Exp (Value : Real) return Real;
   function Sin_Cos (Value : Real) return Pair;

   function Atan2 (Y, X : Real) return Real;
   --  The angle of the point (X, Y) (Rust y.atan2(x)).

   function Hypot (X, Y : Real) return Real;
   --  The square root of X*X + Y*Y without early overflow.
end Ricemath_Hep_Spectral.Float_Ops;
