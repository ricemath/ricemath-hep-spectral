with Ricemath_Hep_Spectral.Float_Ops;

package body Ricemath_Hep_Spectral.Filter_Support
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);

   function Length_Check
     (Name : String; Found, Expected : Natural; Exact : Boolean)
      return Error_Value is
   begin
      if Found < Expected or else (Exact and then Found /= Expected) then
         return Length_Error (Name, Expected, Found);
      end if;
      return (Kind => Ok);
   end Length_Check;

   function Finite_Check
     (Name : String; Values : Kinds.Real_List) return Error_Value is
   begin
      for V of Values loop
         if not Ops.Is_Finite (V) then
            return Invalid_Input_Error (Name, "must be finite");
         end if;
      end loop;
      return (Kind => Ok);
   end Finite_Check;

   function Deviations_Check
     (Values : Kinds.Real_List; N : Natural) return Error_Value is
   begin
      if Values'Length /= 1 then
         declare
            Failure : constant Error_Value :=
              Length_Check ("std_dev", Values'Length, N, True);
         begin
            if Failure.Kind /= Ok then
               return Failure;
            end if;
         end;
      end if;
      for V of Values loop
         if not (Ops.Is_Finite (V) and then V >= 0.0) then
            return
              Invalid_Input_Error
                ("std_dev", "must be finite and not negative");
         end if;
      end loop;
      return (Kind => Ok);
   end Deviations_Check;

   function Dot (A, B : Kinds.Real_List) return Real is
      Sum : Real := 0.0;
   begin
      for K in 0 .. Natural'Min (A'Length, B'Length) - 1 loop
         Sum := Sum + A (A'First + K) * B (B'First + K);
      end loop;
      return Sum;
   end Dot;

   function Computed_Check
     (Value : Real; Function_Name : String) return Error_Value is
   begin
      if Ops.Is_Finite (Value) then
         return (Kind => Ok);
      end if;
      return Overflow_Error (Function_Name);
   end Computed_Check;
end Ricemath_Hep_Spectral.Filter_Support;
