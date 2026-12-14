pragma Ada_2022;

with AUnit.Test_Caller;
with Test_Cases;

package body Suite is
   package Caller is new AUnit.Test_Caller (Test_Cases.Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("Version equals Cargo.toml",
                                 Test_Cases.Test_Version'Access));
      S.Add_Test (Caller.Create ("Error text, Float",
                                 Test_Cases.Test_Text_Float'Access));
      S.Add_Test (Caller.Create ("Error text, Long_Float",
                                 Test_Cases.Test_Text_Long'Access));
      return S;
   end Suite;
end Suite;
