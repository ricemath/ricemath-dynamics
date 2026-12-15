pragma Ada_2022;

with Ada.Command_Line;
with AUnit;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ada.Text_IO;
with Ricemath_Dynamics;

procedure Test_Main is

   package CF is new Ricemath_Dynamics (Float);
   package CL is new Ricemath_Dynamics (Long_Float);

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   --  Read at run time from Cargo.toml, so the compare is not static.
   function Cargo_Version return String is
      F : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "../Cargo.toml");
      loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if L'Length > 11 and then L (L'First .. L'First + 9) = "version = "
            then
               Ada.Text_IO.Close (F);
               return L (L'First + 11 .. L'Last - 1);
            end if;
         end;
      end loop;
   end Cargo_Version;

   procedure Test_Version (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Assert (CF.Version = Cargo_Version, "version Float");
      Assert (CL.Version = Cargo_Version, "version Long_Float");
   end Test_Version;

   procedure Test_Text_Float (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Assert
        (CF.Error_Text (CF.Invalid ("dt", "x")) = "invalid input dt: x",
         "invalid");
      Assert
        (CF.Error_Text ((Kind => CF.Unstable, Limit => 0.5))
         = "unstable: dt must be less than 0.5",
         "unstable");
      Assert
        (CF.Error_Text ((Kind => CF.Not_Positive_Definite, Column => 1))
         = "mass matrix not positive definite at column 1",
         "npd");
      Assert
        (CF.Error_Text ((Kind => CF.Not_Converged, Sweeps => 30))
         = "no convergence after 30 sweeps",
         "nc");
   end Test_Text_Float;

   procedure Test_Text_Long (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Assert
        (CL.Error_Text (CL.Invalid ("dt", "x")) = "invalid input dt: x",
         "invalid");
      Assert
        (CL.Error_Text ((Kind => CL.Unstable, Limit => 0.5))
         = "unstable: dt must be less than 0.5",
         "unstable");
      Assert
        (CL.Error_Text ((Kind => CL.Unstable, Limit => 2.0))
         = "unstable: dt must be less than 2",
         "unstable 2");
      Assert
        (CL.Error_Text ((Kind => CL.Not_Positive_Definite, Column => 1))
         = "mass matrix not positive definite at column 1",
         "npd");
      Assert
        (CL.Error_Text ((Kind => CL.Not_Converged, Sweeps => 30))
         = "no convergence after 30 sweeps",
         "nc");
   end Test_Text_Long;

   procedure Test_Count_Bounds (T : in out Fixture) is
      pragma Unreferenced (T);
      Last        : constant String := Natural'Image (Natural'Last);
      Digits_Text : constant String := Last (Last'First + 1 .. Last'Last);
   begin
      Assert
        (CF.Error_Text ((Kind => CF.Not_Positive_Definite, Column => 0))
         = "mass matrix not positive definite at column 0",
         "zero column");
      Assert
        (CL.Error_Text ((Kind => CL.Not_Converged, Sweeps => 0))
         = "no convergence after 0 sweeps",
         "zero sweeps");
      Assert
        (CF.Error_Text ((Kind => CF.Not_Converged, Sweeps => Natural'Last))
         = "no convergence after " & Digits_Text & " sweeps",
         "last sweeps");
      Assert
        (CL.Error_Text
           ((Kind => CL.Not_Positive_Definite, Column => Natural'Last))
         = "mass matrix not positive definite at column " & Digits_Text,
         "last column");
   end Test_Count_Bounds;

   package Caller is new AUnit.Test_Caller (Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test
        (Caller.Create ("Version equals Cargo.toml", Test_Version'Access));
      S.Add_Test (Caller.Create ("Error text, Float", Test_Text_Float'Access));
      S.Add_Test
        (Caller.Create ("Error text, Long_Float", Test_Text_Long'Access));
      S.Add_Test
        (Caller.Create
           ("Integer error text boundaries", Test_Count_Bounds'Access));
      return S;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   use type AUnit.Status;
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Main;
