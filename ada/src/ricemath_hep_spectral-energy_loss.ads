--  Landau density with Gaussian resolution, from its characteristic
--  function (src/energy_loss.rs). The location is that of the standard
--  Landau variable, not its most probable value: use Mode for the latter.
--  The inner work runs in Long_Float for every Real, as in Rust.

with Ricemath_Hep_Spectral.Types;

generic
   type Real is digits <>;
   with package Kinds is new Ricemath_Hep_Spectral.Types (Real);
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Energy_Loss with SPARK_Mode => Off is
   function Pdf (X : Real; P : Kinds.Langaus) return Kinds.Real_Result;
   --  Density of location + width * Landau + sigma * Normal (0, 1), in the
   --  inverse unit of X. Characteristic function: exp (-pi t / 2 - i t ln t)
   --  times exp (-(sigma t)**2 / 2).
   --  Errors: Invalid_Input "location" or "x" when not finite, "width" when
   --  not finite or not positive, "sigma" when not finite or negative;
   --  Overflow "langaus" or "langaus_pdf" when a value does not fit.

   function Cdf (X : Real; P : Kinds.Langaus) return Kinds.Real_Result;
   --  Probability below X, no unit. Errors are those of Pdf.

   function Pdf_U
     (X : Real; P, Std_Dev : Kinds.Langaus) return Kinds.Pair_Result;
   --  Density and its first-order standard uncertainty from independent
   --  errors of location, width and sigma (Std_Dev, in their own units). X is
   --  exact. Zero errors give zero. Errors: those of Pdf, or Invalid_Input
   --  "std_dev" for a negative or not finite field; Overflow
   --  "langaus uncertainty".

   function Cdf_U
     (X : Real; P, Std_Dev : Kinds.Langaus) return Kinds.Pair_Result;
   --  Distribution and its first-order uncertainty. Errors as for Pdf_U.

   function Mode (P : Kinds.Langaus) return Kinds.Real_Result;
   --  Most probable value, in the unit of location: the zero of the density
   --  derivative, found by bisection. Errors: those of Pdf for the
   --  parameters; Overflow "langaus_mode".
end Ricemath_Hep_Spectral.Energy_Loss;
