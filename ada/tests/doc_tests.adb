with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Doc_Example;

package body Doc_Tests is
   use AUnit.Assertions;

   package Line_Vectors is new Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Lines is Line_Vectors.Vector;

   Doc_Path     : constant String := "docs/ada.md";
   Example_Path : constant String := "ada/examples/doc_example.adb";
   Alire_Path   : constant String := "ada/alire.toml";
   Readme_Path  : constant String := "README.md";
   Source_Path  : constant String := "ada/src";
   --  The gate runs the tests from the root of the repository.

   type Text_Access is access constant String;
   type Text_List is array (Positive range <>) of Text_Access;

   function Lower (Item : String) return String renames Ada.Characters.Handling.To_Lower;

   function Read_Lines (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Find (Item : Lines; Text : String; From : Positive := 1) return Natural is
   begin
      for K in From .. Natural (Item.Length) loop
         if Lower (Item (K)) = Lower (Text) then
            return K;
         end if;
      end loop;
      return 0;
   end Find;

   function Is_Heading (Text : String) return Boolean
   is (Text'Length >= 2 and then Text (Text'First .. Text'First + 1) = "##");

   function Contains (Text, Part : String) return Boolean
   is (Ada.Strings.Fixed.Index (Text, Part) > 0);

   function Block (Item : Lines; Start : Positive) return Lines is
      --  The lines between the line Start and the next line of three quotes.
      Result : Lines;
      K      : Positive := Start + 1;
   begin
      while K <= Natural (Item.Length) and then Item (K) /= "```" loop
         Result.Append (Item (K));
         K := K + 1;
      end loop;
      return Result;
   end Block;

   function Source_Block (Item : Lines; Name : String) return Lines is
      Result : Lines;
      First  : constant Natural := Find (Item, "   --  example: " & Name);
      Plain  : constant Natural := Find (Item, "--  example: " & Name);
      Start  : constant Natural := (if First > 0 then First else Plain);
      K      : Natural := Start + 1;
   begin
      while Start > 0
        and then K <= Natural (Item.Length)
        and then not Contains (Item (K), "--  end example")
      loop
         Result.Append (Item (K));
         K := K + 1;
      end loop;
      return Result;
   end Source_Block;

   function Compare (Label : String; Expected, Found : Lines; First_Line : Positive) return String
   is
      --  An empty text when equal, else the first line that differs.
   begin
      for K in 1 .. Natural'Max (Natural (Expected.Length), Natural (Found.Length)) loop
         declare
            Want : constant String :=
              (if K <= Natural (Expected.Length) then Expected (K) else "(no line)");
            Got  : constant String :=
              (if K <= Natural (Found.Length) then Found (K) else "(no line)");
         begin
            if Want /= Got then
               return
                 Label
                 & ": "
                 & Doc_Path
                 & " line "
                 & Ada.Strings.Fixed.Trim (Natural'Image (First_Line + K - 1), Ada.Strings.Both)
                 & " is '"
                 & Got
                 & "', the example gives '"
                 & Want
                 & "'";
            end if;
         end;
      end loop;
      return "";
   end Compare;

   function Run_Output (Name : String; Dump : String) return Lines is
      --  The text that an example prints; Dump is a work file.
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Dump);
      Ada.Text_IO.Set_Output (File);
      if Lower (Name) = "error" then
         Doc_Example.Run_Error;
      else
         for N in Doc_Example.Example_Name loop
            if Lower (Doc_Example.Example_Name'Image (N)) = Lower (Name) then
               Doc_Example.Run (N);
            end if;
         end loop;
      end if;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Close (File);
      return Read_Lines (Dump);
   end Run_Output;

   function Check_Example (Doc, Source : Lines; Name : String) return String is
      --  The code and the output of the example Name in the document.
      Code_At : constant Natural := Find (Doc, "<!-- example: " & Name & " -->");
      Out_At  : constant Natural := Find (Doc, "<!-- output: " & Name & " -->");
   begin
      if Code_At = 0 then
         return Name & ": no example marker in " & Doc_Path;
      end if;
      declare
         Message : constant String :=
           Compare
             (Name & " code",
              Source_Block (Source, Name),
              Block (Doc, Code_At + 2),
              Code_At + 3);
      begin
         if Message /= "" then
            return Message;
         end if;
      end;
      if Lower (Name) = "setup" then
         return "";
      end if;
      if Out_At = 0 then
         return Name & ": no output marker in " & Doc_Path;
      end if;
      return
        Compare
          (Name & " output",
           Run_Output (Name, "target/ada/tests/example_" & Lower (Name) & ".txt"),
           Block (Doc, Out_At + 2),
           Out_At + 3);
   end Check_Example;

   procedure Test_Examples (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc    : constant Lines := Read_Lines (Doc_Path);
      Source : constant Lines := Read_Lines (Example_Path);
   begin
      Ada.Directories.Create_Path ("target/ada/tests");
      --  Keep the real output of each example in a work file, to read it.
      for N in Doc_Example.Example_Name loop
         declare
            Name : constant String := Doc_Example.Example_Name'Image (N);
            Text : constant Lines := Run_Output (Name, "target/ada/tests/example_" & Lower (Name) & ".txt");
         begin
            Assert (Natural (Text.Length) > 0, Name & " prints nothing");
         end;
      end loop;
      for N in Doc_Example.Example_Name loop
         declare
            Message : constant String :=
              Check_Example (Doc, Source, Doc_Example.Example_Name'Image (N));
         begin
            Assert (Message = "", Message);
         end;
      end loop;
      for Name of Text_List'(new String'("Setup"), new String'("Error")) loop
         declare
            Message : constant String := Check_Example (Doc, Source, Name.all);
         begin
            Assert (Message = "", Message);
         end;
      end loop;
   end Test_Examples;

   procedure Test_Changed_Line (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Expected : Lines;
      Found    : Lines;
   begin
      Expected.Append ("tune: 0.20000000");
      Expected.Append ("uncertainty: 0.00100000");
      Found.Append ("tune: 0.20000000");
      Found.Append ("uncertainty: 0.00100001");
      Assert (Compare ("same", Expected, Expected, 10) = "", "equal lines pass");
      Assert
        (Contains (Compare ("tune", Expected, Found, 10), "line 11 is '"),
         "the changed line is named");
   end Test_Changed_Line;

   function Public_Names return Lines is
      --  The public subprograms of the eleven units of the API.
      Units  : constant Text_List (1 .. 11) :=
        [new String'("energy_loss"),
         new String'("event_shapes"),
         new String'("inversion"),
         new String'("fox_wolfram"),
         new String'("jet_image"),
         new String'("pileup"),
         new String'("pulse"),
         new String'("smear"),
         new String'("transverse"),
         new String'("tune"),
         new String'("waveform")];
      Result : Lines;
   begin
      for Unit of Units loop
         for Row of Read_Lines (Source_Path & "/ricemath_hep_spectral-" & Unit.all & ".ads") loop
            for Kind of Text_List'(new String'("   procedure "), new String'("   function ")) loop
               if Row'Length > Kind.all'Length and then Row (Row'First .. Row'First + Kind.all'Length - 1) = Kind.all then
                  declare
                     Rest : constant String := Row (Row'First + Kind.all'Length .. Row'Last);
                     Stop : constant Natural := Ada.Strings.Fixed.Index (Rest, " ");
                  begin
                     Result.Append (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1));
                  end;
               end if;
            end loop;
         end loop;
      end loop;
      return Result;
   end Public_Names;

   procedure Test_Sections (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc   : constant Lines := Read_Lines (Doc_Path);
      Names : constant Lines := Public_Names;
      Labels : constant Text_List (1 .. 8) :=
        [new String'("**In plain words:**"),
         new String'("**Call:**"),
         new String'("**Inputs:**"),
         new String'("| Name | Type | Unit | Meaning | Limits |"),
         new String'("**Result:**"),
         new String'("**Errors:**"),
         new String'("**Example:**"),
         new String'("**Method:**")];
   begin
      Assert (Natural (Names.Length) = 37, "37 public subprograms in ada/src");
      for Name of Names loop
         declare
            Head : constant Natural := Find (Doc, "### `" & Name & "`");
            Last : Natural := Head;
         begin
            Assert (Head > 0, Name & " has no section in " & Doc_Path);
            while Last < Natural (Doc.Length)
              and then not Is_Heading (Doc (Last + 1))
            loop
               Last := Last + 1;
            end loop;
            for Label of Labels loop
               declare
                  Found : Boolean := False;
               begin
                  for K in Head .. Last loop
                     Found := Found or else Contains (Doc (K), Label.all);
                  end loop;
                  Assert (Found, Name & " section has no " & Label.all);
               end;
            end loop;
            Assert
              (Find (Doc, "<!-- example: " & Name & " -->", Head) in Head .. Last,
               Name & " section has no example");
         end;
      end loop;
   end Test_Sections;

   procedure Test_Page (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc : constant Lines := Read_Lines (Doc_Path);
   begin
      for Head of Text_List'(new String'("## Install"), new String'("## Quick start"), new String'("## Functions"), new String'("## Errors"), new String'("## Number types"), new String'("## Accuracy"), new String'("## Release notes"), new String'("## Help"), new String'("## Technical notes")) loop
         Assert (Find (Doc, Head.all) > 0, "no heading " & Head.all);
      end loop;
      declare
         Linked : Boolean := False;
      begin
         for Row of Doc loop
            Linked := Linked or else Contains (Row, "(https://justanyone.com)");
         end loop;
         Assert (Linked, "footer link");
      end;
      Assert (Find (Doc, "<!-- user-page -->") > 0, "user page marker");
      Assert (Find (Doc, "alr with ricemath_hep_spectral") > 0, "alr install line");
   end Test_Page;

   procedure Test_Alire (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Item : constant Lines := Read_Lines (Alire_Path);

      function Value (Key : String) return String is
         --  The text to the right of "Key = " on its line, or "".
      begin
         for Row of Item loop
            if Row'Length > Key'Length + 3 and then Row (Row'First .. Row'First + Key'Length + 2) = Key & " = " then
               return Row (Row'First + Key'Length + 3 .. Row'Last);
            end if;
         end loop;
         return "";
      end Value;
   begin
      for Key of Text_List'(new String'("description"), new String'("long-description"), new String'("website"), new String'("authors"), new String'("maintainers"), new String'("maintainers-logins"), new String'("licenses"), new String'("tags")) loop
         Assert (Value (Key.all) /= "", "alire.toml has no " & Key.all);
      end loop;
      --  A quoted text has two quote marks around it.
      Assert (Value ("description")'Length - 2 <= 72, "description has at most 72 characters");
      Assert (Value ("authors") = "[""Kevin J. Rice""]", "authors");
      Assert (Value ("maintainers") = "[""Kevin J. Rice <info@ricemath.com>""]", "maintainers");
      Assert (Value ("maintainers-logins") = "[""justanyone""]", "maintainers-logins");
      Assert (Contains (Value ("website"), "https://ricemath.com"), "website");
      Assert (Contains (Value ("long-description"), "https://ricemath.com/hep-spectral"), "link");
      declare
         Tags  : constant String := Value ("tags");
         Start : Natural := 0;
      begin
         for K in Tags'Range loop
            if Tags (K) = '"' then
               if Start = 0 then
                  Start := K;
               else
                  Assert (K - Start - 1 <= 15, "a tag has at most 15 characters");
                  Start := 0;
               end if;
            end if;
         end loop;
      end;
   end Test_Alire;

   procedure Test_Readme (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for Row of Read_Lines (Readme_Path) loop
         if Contains (Row, "(docs/ada.md)") then
            return;
         end if;
      end loop;
      Assert (False, "README names docs/ada.md");
   end Test_Readme;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Examples'Access, "examples equal the code and output of docs/ada.md");
      Register_Routine (T, Test_Changed_Line'Access, "a changed output line is named");
      Register_Routine (T, Test_Sections'Access, "each public function has a section");
      Register_Routine (T, Test_Page'Access, "the page has its headings and footer");
      Register_Routine (T, Test_Alire'Access, "alire.toml has every field");
      Register_Routine (T, Test_Readme'Access, "README names the Ada page");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Documents");
   end Name;
end Doc_Tests;
