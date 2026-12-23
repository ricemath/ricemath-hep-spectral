--  The public structs of src/, generic over the float type.

generic
   type Real is digits <>;
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Types with SPARK_Mode => Off is
   type Langaus is record
      Location : Real;  --  Standard Landau location, not the mode.
      Width    : Real;  --  Positive scale of the Landau variable.
      Sigma    : Real;  --  Gaussian deviation; zero gives pure Landau.
   end record;

   type Inverted is record
      Value : Real;  --  The result.
      Error : Real;  --  Largest absolute error estimate, never negative.
   end record;

   type Inversion_Limits is record
      Tolerance  : Real;      --  Tail estimate at which the integration stops.
      T_Max      : Real;      --  The largest t of the integral.
      Max_Panels : Natural;   --  The largest number of panels; 0 is an error.
   end record;

   type Vector3 is array (1 .. 3) of Real;  --  [px, py, pz]

   type Momentum_List is array (Positive range <>) of Vector3;

   type Real_List is array (Positive range <>) of Real;

   type Phi_Value is record
      Re : Real;  --  Real part of phi (t).
      Im : Real;  --  Imaginary part of phi (t).
   end record;

   type Real_Result is record
      Error : Error_Value;  --  Kind Ok when Value is valid.
      Value : Real;
   end record;

   type Pair_Result is record
      Error       : Error_Value;  --  Kind Ok when both values are valid.
      Value       : Real;
      Uncertainty : Real;
   end record;

   type Inverted_Result is record
      Error : Error_Value;  --  Kind Ok when Item is valid.
      Item  : Inverted;
   end record;
end Ricemath_Hep_Spectral.Types;
