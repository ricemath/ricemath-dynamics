pragma Ada_2022;

with AUnit.Assertions; use AUnit.Assertions;
with Ada.Text_IO;
with Ricemath_Dynamics;
with Ricemath_Dynamics.Core;

package body Test_Cases is

   package CF is new Ricemath_Dynamics.Core (Float);
   package CL is new Ricemath_Dynamics.Core (Long_Float);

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
      Assert (Ricemath_Dynamics.Version = Cargo_Version, "version");
   end Test_Version;

   procedure Test_Text_Float (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Assert (CF.Error_Text (CF.Invalid ("dt", "x")) = "invalid input dt: x",
              "invalid");
      Assert (CF.Error_Text ((Kind => Ricemath_Dynamics.Unstable,
                              Limit => 0.5)) =
              "unstable: dt must be less than 0.5", "unstable");
      Assert (CF.Error_Text ((Kind => Ricemath_Dynamics.Not_Positive_Definite,
                              Column => 1)) =
              "mass matrix not positive definite at column 1", "npd");
      Assert (CF.Error_Text ((Kind => Ricemath_Dynamics.Not_Converged,
                              Sweeps => 30)) =
              "no convergence after 30 sweeps", "nc");
   end Test_Text_Float;

   procedure Test_Text_Long (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Assert (CL.Error_Text (CL.Invalid ("dt", "x")) = "invalid input dt: x",
              "invalid");
      Assert (CL.Error_Text ((Kind => Ricemath_Dynamics.Unstable,
                              Limit => 0.5)) =
              "unstable: dt must be less than 0.5", "unstable");
      Assert (CL.Error_Text ((Kind => Ricemath_Dynamics.Unstable,
                              Limit => 2.0)) =
              "unstable: dt must be less than 2", "unstable 2");
      Assert (CL.Error_Text ((Kind => Ricemath_Dynamics.Not_Positive_Definite,
                              Column => 1)) =
              "mass matrix not positive definite at column 1", "npd");
      Assert (CL.Error_Text ((Kind => Ricemath_Dynamics.Not_Converged,
                              Sweeps => 30)) =
              "no convergence after 30 sweeps", "nc");
   end Test_Text_Long;

end Test_Cases;
