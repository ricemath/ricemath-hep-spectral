--  The public structs of src/, generic over the float type.

generic
   type Real is digits <>;
package Ricemath_Hep_Spectral.Types with
    SPARK_Mode => Off  --  Float formal type: no proof on float arithmetic.
is
   type Langaus is record
      Location :
        Real;  --  Location of the standard Landau variable, not the mode.
      Width    : Real;  --  Positive scale of the Landau variable.
      Sigma    :
        Real;  --  Gaussian standard deviation; zero gives pure Landau.
   end record;

   type Inverted is record
      Value : Real;  --  The result.
      Error :
        Real;  --  Estimate of the largest absolute error; never negative.
   end record;

   type Inversion_Limits is record
      Tolerance  : Real;      --  Tail estimate at which the integration stops.
      T_Max      : Real;      --  The largest t of the integral.
      Max_Panels : Positive;  --  The largest number of panels.
   end record;
end Ricemath_Hep_Spectral.Types;
