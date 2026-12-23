with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;

package body Fixture_Reader is

   function Image (Item : Natural) return String is
      Text : constant String := Natural'Image (Item);
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Image;

   function Split (Text : String; Separator : Character) return String_Vectors.Vector is
      Result : String_Vectors.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Separator then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;

   procedure Add_Line
     (Item : in out Table; Source : String; Number : Positive; Text : String)
   is
      Line : constant String :=
        (if Text'Length > 0 and then Text (Text'Last) = ASCII.CR
         then Text (Text'First .. Text'Last - 1)
         else Text);
   begin
      if Line'Length = 0 or else Line (Line'First) = '#' then
         return;
      end if;
      if Item.Columns.Is_Empty then
         Item.Columns := Split (Line, ASCII.HT);
         return;
      end if;
      declare
         Fields : constant String_Vectors.Vector := Split (Line, ASCII.HT);
      begin
         if Natural (Fields.Length) /= Natural (Item.Columns.Length) then
            raise Fixture_Error
              with
                Source & " line " & Image (Number) & ": "
                & Image (Natural (Fields.Length)) & " fields, expected "
                & Image (Natural (Item.Columns.Length));
         end if;
         Item.Rows.Append (Row'(Line => Number, Fields => Fields));
      end;
   end Add_Line;

   function Parse (Source, Text : String) return Table is
      Result : Table;
      Number : Positive := 1;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.LF then
            Add_Line (Result, Source, Number, Text (Start .. I - 1));
            Number := Number + 1;
            Start := I + 1;
         end if;
      end loop;
      if Start <= Text'Last then
         Add_Line (Result, Source, Number, Text (Start .. Text'Last));
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      use Ada.Strings.Unbounded;
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            raise Fixture_Error with Path & ": cannot open";
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File));
         Append (Text, ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (Path, To_String (Text));
   end Read;

   function Column (Item : Table; Name : String) return Integer is
   begin
      for I in Item.Columns.First_Index .. Item.Columns.Last_Index loop
         if Item.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return -1;
   end Column;

   function Count (Item : Table; Function_Name : String) return Natural is
      Total : Natural := 0;
   begin
      for R of Item.Rows loop
         if R.Fields (0) = Function_Name then
            Total := Total + 1;
         end if;
      end loop;
      return Total;
   end Count;

   function Parse_Float (Text : String) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Ada.Strings.Fixed.Index (Lower, "n") > 0 then
         raise Fixture_Error with "not a finite number: " & Text;
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "not a number: " & Text;
   end Parse_Float;
end Fixture_Reader;
