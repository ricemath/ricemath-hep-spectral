--  The reader of tests/fixtures/*.tsv (the Go package internal/fixture and
--  tests/common/mod.rs). A line that starts with '#' or is empty is skipped.
--  The first other line holds the column names.

with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;

package Fixture_Reader is
   Fixture_Error : exception;
   --  The message names the source and the line.

   package String_Vectors is new
     Ada.Containers.Indefinite_Vectors (Natural, String);

   type Row is record
      Line   : Positive;
      Fields : String_Vectors.Vector;
   end record;

   package Row_Vectors is new Ada.Containers.Vectors (Natural, Row);

   type Table is record
      Columns : String_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   function Parse (Source, Text : String) return Table;
   --  Text has lines that end with LF (CR before LF is removed).

   function Read (Path : String) return Table;

   function Column (Item : Table; Name : String) return Integer;
   --  The index of a column, or -1.

   function Count (Item : Table; Function_Name : String) return Natural;
   --  The number of rows whose first field is Function_Name.

   function Split (Text : String; Separator : Character) return String_Vectors.Vector;

   function Parse_Float (Text : String) return Long_Float;
   --  Decimal text. nan and inf are refused: no fixture holds one.
end Fixture_Reader;
