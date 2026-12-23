--  Shared checks of the detector filters (filter_support in src/pulse.rs).
--  Each check gives an Error_Value; the kind Ok means no error.

with Ricemath_Hep_Spectral.Types;

generic
   type Real is digits <>;
   with package Kinds is new Ricemath_Hep_Spectral.Types (Real);
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Filter_Support with SPARK_Mode => Off is
   function Length_Check
     (Name : String; Found, Expected : Natural; Exact : Boolean)
      return Error_Value;
   --  Length error when Found < Expected, or Found /= Expected if Exact.

   function Finite_Check
     (Name : String; Values : Kinds.Real_List) return Error_Value;
   --  Invalid_Input "must be finite" when a value is not finite.

   function Deviations_Check
     (Values : Kinds.Real_List; N : Natural) return Error_Value;
   --  One value, or N values, each finite and not negative (name std_dev).

   function Dot (A, B : Kinds.Real_List) return Real;
   --  The inner product of two lists of the same length, in index order.

   function Computed_Check
     (Value : Real; Function_Name : String) return Error_Value;
   --  Overflow error when Value is not finite.
end Ricemath_Hep_Spectral.Filter_Support;
