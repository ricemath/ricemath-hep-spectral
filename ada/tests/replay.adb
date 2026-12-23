with Fixture_Reader;

package body Replay is
   use Ricemath_Hep_Spectral;

   function Limit (Factor : Long_Float; Scale : String) return Long_Float is
     (Factor * Long_Float (Real'Epsilon) * Fixture_Reader.Parse_Float (Scale));

   function Within (Got, Want, Bound : Long_Float) return Boolean is
     (abs (Got - Want) <= Bound);

   function Kind_Text (Item : Error_Value) return String is
   begin
      case Item.Kind is
         when Ok =>
            return "";

         when Invalid_Input =>
            return "invalid_input:" & Names.To_String (Item.Input_Name);

         when Length =>
            return "length:" & Names.To_String (Item.Length_Name);

         when Overflow =>
            return "overflow";

         when Write =>
            return "write";
      end case;
   end Kind_Text;

   function Kind_Matches (Want : String; Item : Error_Value) return Boolean is
      Got : constant String := Kind_Text (Item);
   begin
      return
        Item.Kind /= Ok
        and then
          (Got = Want
           or else
             (Got'Length > Want'Length
              and then Got (Got'First .. Got'First + Want'Length) = Want & ':'));
   end Kind_Matches;

   function Compare
     (Got : Value_List; Want : String; Bound : Long_Float; Worst : in out Long_Float)
      return Boolean
   is
      Items : constant Fixture_Reader.String_Vectors.Vector :=
        Fixture_Reader.Split (Want, ',');
      Next  : Natural := Got'First;
      Ok    : Boolean := True;
   begin
      for Item of Items loop
         if Item /= "" then
            if Next > Got'Last then
               return False;
            end if;
            declare
               Expected : constant Long_Float := Fixture_Reader.Parse_Float (Item);
               Diff     : constant Long_Float := abs (Got (Next) - Expected);
            begin
               if Diff <= Bound then
                  Worst := Long_Float'Max (Worst, Diff);
               else
                  Ok := False;
               end if;
            end;
            Next := Next + 1;
         end if;
      end loop;
      return Ok and then Next = Got'Last + 1;
   end Compare;

   function Whole (Args, Error, Value, Scale : String) return Boolean is
     (Args'Length > 0
      and then (Error = "" or else Value = "")
      and then (for all C of Scale => C /= ';'));
end Replay;
