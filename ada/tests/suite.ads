pragma Ada_2022;

with AUnit.Test_Suites;

package Suite is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Suite;
