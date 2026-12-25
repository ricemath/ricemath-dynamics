with Ada.Command_Line;
with AUnit;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ada.Containers;
with Ada.Exceptions;
with Ada.Directories;
with Ada.Text_IO;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Dynamics;
with Dynamics_Tests;
with Modal_Tests;
with Modal_Replay_Tests;
with Newmark_Tests;
with Piecewise_Tests;
with Pulse_Spectrum_Tests;
with Ductility_Energy_Tests;
with Newmark_Support_Tests;
with Doc_Tests;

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

   --  The row counts of the Go reader (go/dynamics_test.go).
   procedure Test_Row_Counts (T : in out Fixture) is
      pragma Unreferenced (T);
      Dir : constant String := "../tests/fixtures/";
      use type Ada.Containers.Count_Type;
   begin
      Assert
        (Fixture_Reader.Read (Dir & "cases.tsv").Rows.Length = 1935,
         "cases.tsv rows");
      Assert
        (Fixture_Reader.Read (Dir & "cases_f32.tsv").Rows.Length = 1935,
         "cases_f32.tsv rows");
      Assert
        (Fixture_Reader.Read (Dir & "records.tsv").Rows.Length = 4,
         "records.tsv rows");
      Assert
        (Fixture_Reader.Column (Fixture_Reader.Read (Dir & "cases.tsv"), "k")
         = 10,
         "column k");
   end Test_Row_Counts;

   procedure Test_Numbers (T : in out Fixture) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      use Fixture_Replay;
   begin
      Assert (Number ("-") /= Number ("-"), "dash is NaN");
      Assert (Number ("inf") > Long_Float'Last, "inf");
      Assert (Number ("-inf") < -Long_Float'Last, "-inf");
      Assert (Number ("0.5") = 0.5, "plain");
      Assert (Same_Bits (Number ("nan"), Number ("-")), "NaN equal");
      Assert (not Same_Bits (0.0, -0.0), "signed zero differs");
      Assert (Route_O (1.0, 1.0, 1.0, 16.0, 1.0E-16), "route O");
      Assert (not Route_O (2.0, 1.0, 1.0, 16.0, 1.0E-16), "route O fails");
      Assert (Route_X (1.0, 1.0, 1.0, 1.0, 16.0, 1.0E-16), "route X");
      Assert
        (Route_O (Number ("inf"), Number ("inf"), 1.0, 1.0, 1.0),
         "route O uses the Rust greater-than rejection");
      Assert
        (Route_X
           (Number ("inf"), Number ("inf"), Number ("inf"), 1.0, 1.0, 1.0),
         "route X infinity");
      Assert (not Route_O (Number ("nan"), 0.0, 1.0, 1.0, 1.0), "reject NaN");
      Assert (not Route_X (4.0, 1.0, 1.0, 1.0, 1.0, 1.0), "route X fails");
   end Test_Numbers;

   procedure Test_Bad_Row (T : in out Fixture) is
      pragma Unreferenced (T);
      F    : Ada.Text_IO.File_Type;
      Path : constant String := "../target/ada/bad_row.tsv";
      Tab  : constant Character := Character'Val (9);

   begin
      Ada.Directories.Create_Path ("../target/ada");
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (F, "# comment");
      Ada.Text_IO.Put_Line (F, "a" & Tab & "b");
      Ada.Text_IO.Put_Line (F, "1" & Tab & "2");
      Ada.Text_IO.Put_Line (F, "3");
      Ada.Text_IO.Close (F);
      declare
         T1 : Fixture_Reader.Table;
         pragma Unreferenced (T1);
      begin
         T1 := Fixture_Reader.Read (Path);
         Assert (False, "bad row must raise");
      exception
         when E : Fixture_Reader.Bad_Row =>
            Assert
              (Ada.Exceptions.Exception_Message (E) (1 .. Path'Length + 3)
               = Path & ": 4",
               "message names the line");
      end;
   end Test_Bad_Row;

   --  Given a malformed table, when Read fails, then the file is closed.
   procedure Test_Reopen (T : in out Fixture) is
      pragma Unreferenced (T);
      F    : Ada.Text_IO.File_Type;
      Path : constant String := "../target/ada/reopen.tsv";
      Tab  : constant Character := Character'Val (9);
   begin
      Ada.Directories.Create_Path ("../target/ada");
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (F, "a" & Tab & "b");
      Ada.Text_IO.Put_Line (F, "1");
      Ada.Text_IO.Close (F);
      for I in 1 .. 2 loop
         declare
            Data : Fixture_Reader.Table;
            pragma Unreferenced (Data);
         begin
            Data := Fixture_Reader.Read (Path);
            Assert (False, "bad row must raise");
         exception
            when Fixture_Reader.Bad_Row =>
               null;
         end;
      end loop;
   end Test_Reopen;

   --  Given empty fields, when read, then field contents are preserved.
   procedure Test_Fields (T : in out Fixture) is
      pragma Unreferenced (T);
      F    : Ada.Text_IO.File_Type;
      Path : constant String := "../target/ada/fields.tsv";
      Tab  : constant Character := Character'Val (9);
      use Fixture_Reader;
      use Ada.Strings.Unbounded;
   begin
      Ada.Directories.Create_Path ("../target/ada");
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (F, "# comment");
      Ada.Text_IO.Put_Line (F, "a" & Tab & "b" & Tab & "c");
      Ada.Text_IO.Put_Line (F, Tab & "middle" & Tab);
      Ada.Text_IO.Close (F);
      declare
         Data : constant Table := Read (Path);
         use type Ada.Containers.Count_Type;
      begin
         Assert (Data.Rows.Length = 1, "one data row");
         Assert (To_String (Data.Rows (1) (1)) = "", "leading empty");
         Assert (To_String (Data.Rows (1) (2)) = "middle", "middle");
         Assert (To_String (Data.Rows (1) (3)) = "", "trailing empty");
         Assert (Column (Data, "missing") = 0, "absent column");
      end;
   end Test_Fields;

   --  Given the Go helper inputs, when converted, then Rust rounding is kept.
   procedure Test_Float_Helpers (T : in out Fixture) is
      pragma Unreferenced (T);
      use Fixture_Replay;
      N : constant Long_Float := Fixture_Reader.Number ("nan");
      Z : constant Long_Float := -0.0;
   begin
      Assert (CF.From_U32 (16_777_217) = 16_777_216.0, "round u32 to Float");
      Assert (CL.From_U32 (16_777_217) = 16_777_217.0, "exact u32 to Long");
      Assert (CF.From_F64 (16_777_217.0) = 16_777_216.0, "round f64");
      Assert (CF.To_F64 (0.5) = 0.5, "extend Float");
      Assert
        (not CF.Is_Finite (CF.From_F64 (Long_Float'Last)), "overflow rounds");
      Assert (CF.Is_NaN (CF.From_F64 (N)), "NaN conversion");
      Assert
        (not CF.Is_Finite (CF.From_F64 (Fixture_Reader.Number ("inf"))),
         "infinity conversion");
      Assert (CL.Is_NaN (N), "NaN classification");
      Assert (not CL.Is_Finite (N), "NaN is not finite");
      Assert (not CL.Is_Finite (Fixture_Reader.Number ("inf")), "infinity");
      Assert (CL.Is_Finite (Long_Float'Last), "largest finite");
      Assert (Same_Bits (CL.Min (0.0, Z), Z), "min tie takes second");
      Assert (Same_Bits (CL.Max (Z, 0.0), 0.0), "max tie takes second");
      Assert (CL.Min (N, 1.0) = 1.0, "min first NaN");
      Assert (CL.Is_NaN (CL.Min (1.0, N)), "min second NaN");
      Assert (CL.Max (N, 1.0) = 1.0, "max first NaN");
      Assert (CL.Is_NaN (CL.Max (1.0, N)), "max second NaN");
      Assert (Same_Bits (CL.Abs_Value (Z), 0.0), "abs clears zero sign");
      Assert (Same_Bits32 (CF.Abs_Value (-0.0), 0.0), "Float abs sign");
      Assert (CF.To_F64 (CF.Epsilon) = 2.0**(-23), "Float epsilon");
      Assert (CL.To_F64 (CL.Epsilon) = 2.0**(-52), "Long epsilon");
   end Test_Float_Helpers;

   procedure Test_Dynamics (T : in out Fixture) is
      pragma Unreferenced (T);
      procedure Run_Float is new Dynamics_Tests (Float);
      procedure Run_Long is new Dynamics_Tests (Long_Float);
      procedure Modal_Float is new Modal_Tests (Float);
      procedure Modal_Long is new Modal_Tests (Long_Float);
      procedure Replay_Float is new Modal_Replay_Tests (Float);
      procedure Replay_Long is new Modal_Replay_Tests (Long_Float);
      procedure Piecewise_Float is new Piecewise_Tests (Float);
      procedure Piecewise_Long is new Piecewise_Tests (Long_Float);
      procedure Pulse_Float is new Pulse_Spectrum_Tests (Float);
      procedure Pulse_Long is new Pulse_Spectrum_Tests (Long_Float);
      procedure Duct_Float is new Ductility_Energy_Tests (Float);
      procedure Duct_Long is new Ductility_Energy_Tests (Long_Float);
      procedure Newmark_Float is new Newmark_Tests (Float);
      procedure Newmark_Long is new Newmark_Tests (Long_Float);
      procedure Support_Float is new Newmark_Support_Tests (Float);
      procedure Support_Long is new Newmark_Support_Tests (Long_Float);
   begin
      Run_Float;
      Run_Long;
      Modal_Float;
      Modal_Long;
      Replay_Float;
      Replay_Long;
      Piecewise_Float;
      Piecewise_Long;
      Pulse_Float;
      Pulse_Long;
      Duct_Float;
      Duct_Long;
      Newmark_Float;
      Newmark_Long;
      Support_Float;
      Support_Long;
      Doc_Tests;
   end Test_Dynamics;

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
      S.Add_Test
        (Caller.Create ("Fixture row counts", Test_Row_Counts'Access));
      S.Add_Test (Caller.Create ("Fixture numbers", Test_Numbers'Access));
      S.Add_Test
        (Caller.Create ("Bad row names the line", Test_Bad_Row'Access));
      S.Add_Test
        (Caller.Create ("Failed read closes file", Test_Reopen'Access));
      S.Add_Test (Caller.Create ("Empty table fields", Test_Fields'Access));
      S.Add_Test (Caller.Create ("Float helpers", Test_Float_Helpers'Access));
      S.Add_Test
        (Caller.Create
           ("Dynamics and modal helpers, both types", Test_Dynamics'Access));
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
