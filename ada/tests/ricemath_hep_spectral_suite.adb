with Doc_Tests;
with Error_Tests;
with Port_Tests;
with Replay_Tests;
with Shape_Tests;

package body Ricemath_Hep_Spectral_Suite is
   Result : aliased AUnit.Test_Suites.Test_Suite;
   Cases  : aliased Error_Tests.Test_Case;
   Replays : aliased Replay_Tests.Test_Case;
   Ports   : aliased Port_Tests.Test_Case;
   Docs    : aliased Doc_Tests.Test_Case;
   Shapes  : aliased Shape_Tests.Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test (Result'Access, Cases'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Replays'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Ports'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Docs'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Shapes'Access);
      return Result'Access;
   end Suite;
end Ricemath_Hep_Spectral_Suite;
