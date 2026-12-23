--  Density and distribution from a characteristic function, with an error
--  value (src/inversion.rs). The Gil-Pelaez formulas give
--  f (x) = 1/pi * integral 0..inf of Re (exp (-i t x) phi (t)) dt and
--  F (x) = 1/2 - 1/pi * integral 0..inf of Im (exp (-i t x) phi (t)) / t dt.
--  A 16-point Gauss-Legendre rule runs on panels. The error value adds the
--  panel gaps, a rounding term and an estimate of the cut tail.

with Ricemath_Hep_Spectral.Types;

generic
   type Real is digits <>;
   with package Kinds is new Ricemath_Hep_Spectral.Types (Real);
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Inversion with SPARK_Mode => Off is
   function Density_At
     (Phi    : not null access function (T : Real) return Kinds.Phi_Value;
      X      : Real;
      Limits : Kinds.Inversion_Limits) return Kinds.Inverted_Result;
   --  The density f (X) of the law with the characteristic function Phi, in
   --  the inverse unit of X. Phi gives phi (t) for t >= 0.
   --  Errors: Invalid_Input "x" when not finite; "limits" when the tolerance
   --  or t_max is not finite and above 0, or max_panels is 0; "phi" when Phi
   --  returns a value that is not finite.

   function Distribution_At
     (Phi    : not null access function (T : Real) return Kinds.Phi_Value;
      X      : Real;
      Limits : Kinds.Inversion_Limits) return Kinds.Inverted_Result;
   --  The distribution F (X), no unit. Errors are those of Density_At.
end Ricemath_Hep_Spectral.Inversion;
