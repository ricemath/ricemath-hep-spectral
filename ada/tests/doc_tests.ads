with AUnit;
with AUnit.Test_Cases;

package Doc_Tests is
   --  Checks of docs/ada.md, ada/alire.toml and the examples of ada/examples/.
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Test_Case);
   overriding function Name (T : Test_Case) return AUnit.Message_String;
end Doc_Tests;
