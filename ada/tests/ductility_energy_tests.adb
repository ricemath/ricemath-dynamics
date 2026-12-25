with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader;        use Fixture_Reader;
with Fixture_Replay;        use Fixture_Replay;
with Ricemath_Dynamics.Newmark;
with Ricemath_Dynamics.Piecewise;
with Ricemath_Dynamics.Spectrum;

--  Replay of tests/data/energy.tsv, elastoplastic.tsv and ductility.tsv (the
--  f32 files for Float), and the input errors of tests/ductility.rs and
--  tests/energy.rs, for energy_history, input_energy_spectrum,
--  newmark_bilinear, ductility_demand, yield_strength_for_ductility and
--  constant_ductility_spectrum.

procedure Ductility_Energy_Tests is
   package Core is new Ricemath_Dynamics (Real);
   package W is new Core.Piecewise;
   package N is new Core.Newmark;
   package S is new Core.Spectrum;
   use Core;
   use type W.Row2_Array;
   use type S.Row3_Array;
   subtype Numbers is S.Load_Array;
   Max_Count : constant := 20_000;
   Records   : constant Table := Read ("../tests/fixtures/records.tsv");
   F32       : constant Boolean := Real'Machine_Mantissa = 24;
   Suffix    : constant String := (if F32 then "_f32.tsv" else ".tsv");

   function Split (Text : String) return Numbers is
      V     : Numbers (1 .. Max_Count);
      Count : Natural := 0;
      Start : Positive := Text'First;
   begin
      if Text'Length = 0 then
         return [1 .. 0 => 0.0];
      end if;
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = ',' then
            Count := Count + 1;
            V (Count) := Real (Number (Text (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      return V (1 .. Count);
   end Split;

   function Record_Values (Name : String; Count : Natural) return Numbers is
   begin
      for R of Records.Rows loop
         if To_String (R (1)) = Name then
            return Split (To_String (R (2))) (1 .. Count);
         end if;
      end loop;
      return [1 .. 0 => 0.0];
   end Record_Values;

   --  Compares one result with its row (routes O and X) or its error name.
   --  Err is the column of the error field; o, scale, k and x follow it.
   procedure Judge
     (Ok : Boolean; Failure : Error; Y : Real; R : Row; Err : Positive)
   is
      Expected : constant String := To_String (R (Err));
      Tag      : constant String :=
        To_String (R (1)) & " " & To_String (R (Err - 3));
      function Num (I : Positive) return Long_Float
      is (Number (To_String (R (I))));
      E        : constant Long_Float := Long_Float (Epsilon);
   begin
      Assert (Ok = (Expected = "-"), Tag & " kind");
      if not Ok then
         Assert
           (Failure.Kind = Invalid_Input
            and then "InvalidInput:" & Names.To_String (Failure.Name)
                     = Expected,
            Tag & " name");
         return;
      end if;
      Assert
        (Route_O
           (Long_Float (Y), Num (Err + 1), Num (Err + 2), Num (Err + 3), E),
         Tag);
      if To_String (R (Err + 4)) /= "-" then
         Assert
           (Route_X
              (Long_Float (Y),
               Num (Err + 4),
               Num (Err + 1),
               Num (Err + 2),
               Num (Err + 3),
               E),
            Tag & " X");
      end if;
   end Judge;

   function Index_Of (R : Row; Col : Positive) return Natural
   is (Natural'Value (To_String (R (Col))));

   --  tests/data/energy.tsv: energy_history and input_energy_spectrum.
   procedure Energy_Row (R : Row) is
      Name  : constant String := To_String (R (1));
      Kind  : constant String := To_String (R (2));
      A     : constant Numbers := Split (To_String (R (3)));
      Short : constant Natural := (if Kind = "short_out" then 1 else 0);
      Index : constant Natural := Index_Of (R, 5);
   begin
      if Name = "energy_history" then
         declare
            Count : constant Natural := Natural (A (4));
            Ag    : Numbers := Record_Values (To_String (R (4)), Count);
            Sys   : constant Sdof := (A (1), A (2));
            Rows  : Row4_Array (1 .. Count - Short) :=
              [others => [others => 0.0]];
            St    : Status;
         begin
            if Kind = "nan_ag" then
               Ag (Ag'First + 1) := Real (Number ("nan"));
            end if;
            St := W.Energy_History (Sys, A (3), W.Load_Array (Ag), Rows);
            if St.Ok then
               Judge
                 (True,
                  Invalid ("", ""),
                  Rows (Rows'First + Index / 4) (Index mod 4 + 1),
                  R,
                  6);
            else
               Judge (False, St.Failure, Zero, R, 6);
            end if;
         end;
      else
         declare
            Count   : constant Natural := Natural (A (3));
            Ag      : Numbers := Record_Values (To_String (R (4)), Count);
            Periods : constant Numbers := A (4 .. A'Last);
            Rows    : W.Row2_Array (1 .. Periods'Length - Short) :=
              [others => [0.0, 0.0]];
            St      : Status;
         begin
            if Kind = "nan_ag" then
               Ag (Ag'First + 1) := Real (Number ("nan"));
            end if;
            St :=
              W.Input_Energy_Spectrum
                (W.Load_Array (Ag),
                 A (2),
                 A (1),
                 W.Load_Array (Periods),
                 Rows);
            if St.Ok then
               Judge
                 (True,
                  Invalid ("", ""),
                  Rows (Rows'First + Index / 2) (Index mod 2 + 1),
                  R,
                  6);
            else
               Judge (False, St.Failure, Zero, R, 6);
            end if;
         end;
      end if;
   end Energy_Row;

   --  tests/data/elastoplastic.tsv: newmark_bilinear.
   procedure Bilinear_Row (R : Row) is
      A     : constant Numbers := Split (To_String (R (4)));
      P     : constant Numbers := A (6 .. A'Last);
      Len   : constant Natural :=
        (if To_String (R (3)) = "short_out"
         then P'Length - 1
         else P'Length + 1);
      Rows  : Row4_Array (1 .. Len) := [others => [others => 123.0]];
      Index : constant Natural := Index_Of (R, 6);
      St    : constant Status :=
        N.Newmark_Bilinear
          ((A (1), A (2)), A (3), A (4), A (5), N.Load_Array (P), Rows);
   begin
      if St.Ok then
         Judge
           (True,
            Invalid ("", ""),
            Rows (Rows'First + Index / 4) (Index mod 4 + 1),
            R,
            7);
         Assert (Rows (Len) = Row4'(others => 123.0), "extra row stays");
      else
         Judge (False, St.Failure, Zero, R, 7);
         Assert (Rows = [1 .. Len => [others => 123.0]], "rows unchanged");
      end if;
   end Bilinear_Row;

   --  tests/data/ductility.tsv: the three ductility functions.
   procedure Ductility_Row (R : Row) is
      Name  : constant String := To_String (R (1));
      A     : constant Numbers := Split (To_String (R (4)));
      Ag    : constant Numbers := A (6 .. A'Last - 1);
      Work  : Row4_Array (1 .. Ag'Length + 1) := [others => [others => 0.0]];
      Sys   : constant Sdof := (A (1), A (2));
      Index : constant Natural := Index_Of (R, 6);
      Value : S.Real_Result;
      Rows  : S.Row3_Array (1 .. 1) := [others => [0.0, 0.0, 0.0]];
      St    : Status := (Ok => True);
   begin
      if Name = "constant_ductility_spectrum" then
         St :=
           S.Constant_Ductility_Spectrum
             (Ag, A (5), A (2), A (3), A (4), [A (1)], Work, Rows);
         if St.Ok then
            Value := (Ok => True, Value => Rows (1) (Index + 1));
         else
            Value := (Ok => False, Failure => St.Failure);
         end if;
      elsif Name = "ductility_demand" then
         Value := S.Ductility_Demand (Sys, A (A'Last), A (4), A (5), Ag, Work);
      else
         Value :=
           S.Yield_Strength_For_Ductility (Sys, A (3), A (4), A (5), Ag, Work);
      end if;
      if Value.Ok then
         Assert
           (Work (Work'Last) = Row4'(others => 0.0), "extra work row stays");
         Judge (True, Invalid ("", ""), Value.Value, R, 7);
      else
         Judge (False, Value.Failure, Zero, R, 7);
      end if;
   end Ductility_Row;

   procedure Replay
     (File : String; Min_Rows : Natural; Each : access procedure (R : Row))
   is
      Data  : constant Table := Read ("../tests/data/" & File & Suffix);
      Count : Natural := 0;
   begin
      for R of Data.Rows loop
         Count := Count + 1;
         Each (R);
      end loop;
      Assert (Count >= Min_Rows, File & " row count");
   end Replay;

   procedure Named (E : Error; Name : String; Tag : String) is
   begin
      Assert
        (E.Kind = Invalid_Input and then Names.To_String (E.Name) = Name, Tag);
   end Named;

   --  Given an invalid argument, then the first invalid name is reported.
   procedure Input_Errors is
      Sys  : constant Sdof := (3.0, 0.05);
      Ag   : constant Numbers := [0.0, 1.0];
      Work : Row4_Array (1 .. 3) := [others => [others => 123.0]];
      Out4 : Row4_Array (1 .. 2) := [others => [others => 7.0]];
      Out2 : W.Row2_Array (1 .. 1) := [others => [7.0, 7.0]];
      Out3 : S.Row3_Array (1 .. 1) := [others => [7.0, 7.0, 7.0]];
      Nan  : constant Real := Real (Number ("nan"));
      St   : Status;
      V    : S.Real_Result;
   begin
      St := W.Energy_History (Sys, 0.0, W.Load_Array (Ag), Out4);
      Assert (not St.Ok, "energy dt status");
      Named (St.Failure, "dt", "energy dt");
      Assert (Out4 = [1 .. 2 => [others => 7.0]], "energy out unchanged");
      St := W.Energy_History (Sys, 0.01, W.Load_Array (Ag), Out4 (1 .. 1));
      Named (St.Failure, "out", "energy out");
      St :=
        W.Input_Energy_Spectrum (W.Load_Array (Ag), 0.01, -1.0, [0.5], Out2);
      Named (St.Failure, "zeta", "spectrum zeta");
      Assert (Out2 = [1 .. 1 => [7.0, 7.0]], "spectrum out unchanged");
      St :=
        W.Input_Energy_Spectrum (W.Load_Array (Ag), 0.01, 0.0, [0.0], Out2);
      Named (St.Failure, "periods", "spectrum periods");
      St := N.Newmark_Bilinear (Sys, Nan, 0.0, 0.01, N.Load_Array (Ag), Work);
      Named (St.Failure, "yield_force", "bilinear yield");
      St := N.Newmark_Bilinear (Sys, 1.0, 1.5, 0.01, N.Load_Array (Ag), Work);
      Named (St.Failure, "hardening", "bilinear hardening");
      Assert (Work = [1 .. 3 => [others => 123.0]], "bilinear unchanged");
      V := S.Ductility_Demand (Sys, 0.0, 0.0, 0.01, Ag, Work);
      Assert (not V.Ok, "demand status");
      Named (V.Failure, "yield_force", "demand yield");
      V := S.Yield_Strength_For_Ductility (Sys, 0.5, 0.0, 0.01, Ag, Work);
      Named (V.Failure, "mu", "strength mu");
      V :=
        S.Yield_Strength_For_Ductility (Sys, 2.0, 0.0, 0.01, [0.0, 0.0], Work);
      Assert (not V.Ok and then V.Failure.Kind = Not_Converged, "zero record");
      St :=
        S.Constant_Ductility_Spectrum
          (Ag, 0.01, 0.05, 2.0, 0.0, [1.0], Work, Out3 (1 .. 0));
      Named (St.Failure, "out", "ductility spectrum out");
      Assert (Out3 = [1 .. 1 => [7.0, 7.0, 7.0]], "spectrum rows unchanged");
   end Input_Errors;

   --  The history peak is the spectrum peak, and mu = 1 gives ratio 1.
   procedure Properties is
      Ag     : constant Numbers := Record_Values ("quake", 200);
      Sys    : constant Sdof := (12.0, 0.05);
      Rows   : Row4_Array (1 .. 200);
      Out2   : W.Row2_Array (1 .. 1);
      Work   : Row4_Array (1 .. 200);
      Out3   : S.Row3_Array (1 .. 1);
      Peak   : Real := Zero;
      System : constant Sdof_Result :=
        (Ok => True, Value => (Tau / 0.5, 0.05));
      St     : Status;
   begin
      Assert
        (W.Energy_History (System.Value, 0.01, W.Load_Array (Ag), Rows).Ok,
         "history");
      for Row of Rows loop
         Peak := Max (Peak, Row (4));
      end loop;
      St :=
        W.Input_Energy_Spectrum (W.Load_Array (Ag), 0.01, 0.05, [0.5], Out2);
      Assert (St.Ok and then Out2 (1) (1) = Peak, "peak is history peak");
      St :=
        S.Constant_Ductility_Spectrum
          (Ag, 0.01, 0.05, 1.0, 0.0, [0.5], Work, Out3);
      Assert (St.Ok and then Out3 (1) (3) = One, "mu 1 ratio");
      Assert (Sys.Omega = 12.0, "system");
   end Properties;

begin
   Replay ("energy", 100, Energy_Row'Access);
   Replay ("elastoplastic", 500, Bilinear_Row'Access);
   Replay ("ductility", 350, Ductility_Row'Access);
   Input_Errors;
   Properties;
end Ductility_Energy_Tests;
