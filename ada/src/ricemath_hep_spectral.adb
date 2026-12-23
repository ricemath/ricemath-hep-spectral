--  SPARK_Mode is Off: bounded strings and concatenation, no proof here.

package body Ricemath_Hep_Spectral
  with SPARK_Mode => Off
is
   function Invalid_Input_Error (Name, Reason : String) return Error_Value
   is (Kind         => Invalid_Input,
       Input_Name   => Names.To_Bounded_String (Name),
       Input_Reason => Names.To_Bounded_String (Reason));

   function Length_Error
     (Name : String; Expected, Found : Natural) return Error_Value
   is (Kind        => Length,
       Length_Name => Names.To_Bounded_String (Name),
       Expected    => Expected,
       Found       => Found);

   function Overflow_Error (Function_Name : String) return Error_Value
   is (Kind          => Overflow,
       Function_Name => Names.To_Bounded_String (Function_Name));

   function Write_Error return Error_Value
   is (Kind => Write);

   function Image (Item : Natural) return String is
      Text : constant String := Natural'Image (Item);
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Image;

   function Message (Item : Error_Value) return String is
   begin
      case Item.Kind is
         when Ok            =>
            return "";

         when Invalid_Input =>
            return
              Names.To_String (Item.Input_Name)
              & ": "
              & Names.To_String (Item.Input_Reason);

         when Length        =>
            return
              Names.To_String (Item.Length_Name)
              & ": length "
              & Image (Item.Found)
              & ", expected "
              & Image (Item.Expected);

         when Overflow      =>
            return
              Names.To_String (Item.Function_Name)
              & ": the value does not fit";

         when Write         =>
            return "the writer reported an error";
      end case;
   end Message;
end Ricemath_Hep_Spectral;
