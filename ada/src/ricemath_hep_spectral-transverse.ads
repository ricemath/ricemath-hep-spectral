--  Ogata's double exponential rule for the order-zero Hankel integral
--  (src/transverse.rs).

with Ricemath_Hep_Spectral.Types;

generic
   type Real is digits <>;
   with package Kinds is new Ricemath_Hep_Spectral.Types (Real);
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Transverse with SPARK_Mode => Off is
   function Transverse_Momentum
     (F     : not null access function (B : Real) return Real;
      Q     : Real;
      Step  : Real;
      Terms : Natural) return Kinds.Inverted_Result;
   --  The transform g (q) = integral 0..inf of f (b) J_0 (q b) b db, by the
   --  rule at nodes x_k / q, with x_k = z_k tanh (pi sinh (h z_k / pi) / 2) and
   --  z_k the zeros of J_0. Step is h, Terms the number of zeros. The rule
   --  runs with h and h / 2; the error value adds their gap, the last 8
   --  terms and a rounding term. Units: if b has the unit L, q has 1/L and g
   --  has the unit of f times L^2.
   --  Errors: Invalid_Input "q" or "step" when not finite and above 0, or
   --  "terms" when 0; "step" when a node is not above 0; "q" when a node does
   --  not fit Real; "f" when F returns a value that is not finite;
   --  Overflow "transverse_momentum" when the result is not finite.
end Ricemath_Hep_Spectral.Transverse;
