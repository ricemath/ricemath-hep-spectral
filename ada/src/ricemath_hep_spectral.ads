--  Spectral and detector-response functions.
--  An error is a value, not an exception.
--  The text of each error is the Rust Display text of src/error.rs.
with Ada.Strings.Bounded;

package Ricemath_Hep_Spectral
  with SPARK_Mode => On
is
   Version : constant String := "0.0.0";

   package Names is new Ada.Strings.Bounded.Generic_Bounded_Length (Max => 96);

   type Status_Kind is (Ok, Invalid_Input, Length, Overflow, Write);
   --  One kind for each variant of the Rust Error, and Ok for no error.

   type Error_Value (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok | Write =>
            null;

         when Invalid_Input =>
            Input_Name   : Names.Bounded_String;
            Input_Reason : Names.Bounded_String;

         when Length =>
            Length_Name : Names.Bounded_String;
            Expected    : Natural;
            Found       : Natural;

         when Overflow =>
            Function_Name : Names.Bounded_String;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error_Value
   with
     Pre =>
       Name'Length <= Names.Max_Length and Reason'Length <= Names.Max_Length;

   function Length_Error
     (Name : String; Expected, Found : Natural) return Error_Value
   with Pre => Name'Length <= Names.Max_Length;

   function Overflow_Error (Function_Name : String) return Error_Value
   with Pre => Function_Name'Length <= Names.Max_Length;

   function Write_Error return Error_Value;

   function Image (Item : Natural) return String;
   --  Decimal digits without a leading space.

   function Message (Item : Error_Value) return String
   with Pre => Item.Kind /= Ok;
   --  The Rust Display text of the error.
end Ricemath_Hep_Spectral;
