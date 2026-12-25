--  The replay of tests/fixtures/event_shapes.tsv and the input rules of
--  src/event_shapes/mod.rs for the Ada port.

with AUnit;
with AUnit.Test_Cases;

package Shape_Tests is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Test_Case);

   overriding function Name (T : Test_Case) return AUnit.Message_String;
end Shape_Tests;
