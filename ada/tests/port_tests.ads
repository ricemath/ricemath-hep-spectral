--  The fixture replay and the ports of the Rust tests of src/energy_loss.rs,
--  src/fox_wolfram.rs and src/inversion.rs.

with AUnit;
with AUnit.Test_Cases;

package Port_Tests is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Test_Case);

   overriding function Name (T : Test_Case) return AUnit.Message_String;
end Port_Tests;
