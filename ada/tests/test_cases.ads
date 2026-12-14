pragma Ada_2022;

with AUnit.Test_Fixtures;

package Test_Cases is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Test_Version (T : in out Fixture);
   procedure Test_Text_Float (T : in out Fixture);
   procedure Test_Text_Long (T : in out Fixture);
end Test_Cases;
