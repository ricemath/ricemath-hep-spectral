--  Print the output of every example of docs/ada.md.

with Ada.Text_IO;
with Doc_Example;

procedure Show_Example is
begin
   for Name in Doc_Example.Example_Name loop
      Ada.Text_IO.Put_Line ("== " & Doc_Example.Example_Name'Image (Name));
      Doc_Example.Run (Name);
   end loop;
   Ada.Text_IO.Put_Line ("== ERROR");
   Doc_Example.Run_Error;
end Show_Example;
