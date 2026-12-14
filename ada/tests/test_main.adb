pragma Ada_2022;

with AUnit.Reporter.Text;
with AUnit.Run;
with Suite;

procedure Test_Main is
   procedure Run is new AUnit.Run.Test_Runner (Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Main;
