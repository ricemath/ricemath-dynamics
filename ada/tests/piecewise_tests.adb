with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader;        use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Dynamics.Free;
with Ricemath_Dynamics.Piecewise;

procedure Piecewise_Tests is
   package Core is new Ricemath_Dynamics (Real);
   package Motion is new Core.Free;
   package N is new Core.Piecewise;
   use Core;
   use N;
   Records : constant Table := Read ("../tests/fixtures/records.tsv");
   NaN     : constant Real := Real (Number ("nan"));
   Inf     : constant Real := Real (Number ("inf"));
   function Split (S : String) return Load_Array is
      V     : Load_Array (1 .. 6001);
      Count : Natural := 0;
      Start : Positive := S'First;
   begin
      for I in S'First .. S'Last + 1 loop
         if I > S'Last or else S (I) = ',' then
            Count := Count + 1;
            V (Count) := Real (Number (S (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      return V (1 .. Count);
   end Split;
   function Load (Name : String; Count : Natural) return Load_Array is
   begin
      for R of Records.Rows loop
         if To_String (R (1)) = Name then
            return Split (To_String (R (2))) (1 .. Count);
         end if;
      end loop;
      Assert (Count = 0, "record must exist");
      return [1 .. 0 => 0.0];
   end Load;
   --  Given both methods' fixture rows, when replayed, then O, X and errors pass.
   procedure Replay_Row (R : Row) is
      A          : constant Load_Array := Split (To_String (R (4)));
      Peak       : constant Boolean := To_String (R (1)) = "piecewise_peak";
      Count      : constant Natural := Natural (A ((if Peak then 4 else 6)));
      P          : constant Load_Array := Load (To_String (R (5)), Count);
      Short      : constant Boolean := To_String (R (3)) = "short_out";
      Out_Rows   : History (-3 .. Count - 4 - Boolean'Pos (Short)) :=
        [others => [others => 123.0]];
      Result     : Peak_Result;
      S          : Status;
      Expected   : constant String := To_String (R (7));
      Label_Text : constant String :=
        To_String (R (3)) & " " & To_String (R (6));
   begin
      if Peak then
         Result := Piecewise_Peak ((A (1), A (2)), A (3), P);
         S :=
           (if Result.Ok
            then (Ok => True)
            else (Ok => False, Failure => Result.Failure));
      else
         S :=
           Piecewise_Exact
             ((A (1), A (2)), A (3), P, [A (4), A (5)], Out_Rows);
      end if;
      Assert (S.Ok = (Expected = "-"), Label_Text & " kind");
      if not S.Ok then
         Assert
           (S.Failure.Kind = Invalid_Input
            and then "InvalidInput:" & Names.To_String (S.Failure.Name)
                     = Expected,
            Label_Text);
         for V of Out_Rows loop
            Assert (V = [123.0, 123.0, 123.0], "error preserves output");
         end loop;
         return;
      end if;
      declare
         Index : constant Natural := Natural'Value (To_String (R (6)));
         Y     : constant Long_Float :=
           Long_Float
             ((if Peak
               then Result.Value
               else Out_Rows (Index / 3 - 3) (Index mod 3 + 1)));
         O     : constant Long_Float := Number (To_String (R (8)));
         Scale : constant Long_Float := Number (To_String (R (9)));
         K     : constant Long_Float := Number (To_String (R (10)));
      begin
         Assert
           (Fixture_Replay.Route_O (Y, O, Scale, K, Long_Float (Epsilon)),
            Label_Text & " O");
         if To_String (R (11)) /= "-" then
            Assert
              (Fixture_Replay.Route_X
                 (Y,
                  Number (To_String (R (11))),
                  O,
                  Scale,
                  K,
                  Long_Float (Epsilon)),
               Label_Text & " X");
         end if;
      end;
   end Replay_Row;
   procedure Replay is
      Path         : constant String :=
        (if Real'Machine_Mantissa = 24 then "cases_f32.tsv" else "cases.tsv");
      Data         : constant Table := Read ("../tests/fixtures/" & Path);
      Rows, Errors : array (Boolean) of Natural := [others => 0];
      Peak         : Boolean;
   begin
      for R of Data.Rows loop
         if To_String (R (1)) in "piecewise_exact" | "piecewise_peak" then
            Peak := To_String (R (1)) = "piecewise_peak";
            Rows (Peak) := Rows (Peak) + 1;
            if To_String (R (7)) /= "-" then
               Errors (Peak) := Errors (Peak) + 1;
            end if;
            Replay_Row (R);
         end if;
      end loop;
      Assert (Rows (True) = 6 and Errors (True) = 1, "peak coverage");
      Assert (Rows (False) = 165 and Errors (False) = 3, "exact coverage");
   end Replay;
   --  Given constant loads, when stepped, then the free solution and monotonicity agree.
   procedure Constant_Loads is
      Zetas : constant Load_Array := [0.05, 1.5];
      Tol   : constant Real :=
        (if Real'Machine_Mantissa = 24
         then 512.0 * Epsilon
         else Real (Long_Float'(1.0E-13)));
   begin
      for Z of Zetas loop
         declare
            W           : constant Real := (if Z > 1.0 then 10.0 else 4.0);
            Sys         : constant Sdof := (W, Z);
            P           : constant Load_Array (1 .. 400) := [others => W * W];
            Output      : History (1 .. 400);
            S           : constant Status :=
              Piecewise_Exact (Sys, 0.01, P, [0.0, 0.0], Output);
            T, Previous : Real := 0.0;
         begin
            Assert (S.Ok, "constant status");
            for V of Output loop
               declare
                  F : constant Motion.State_Result :=
                    Motion.Free_Response (Sys, -1.0, 0.0, T);
               begin
                  Assert
                    (F.Ok and then abs (V (1) - (1.0 + F.Value (1))) < Tol,
                     "step");
               end;
               if Z > 1.0 then
                  Assert
                    (V (1) + Tol >= Previous and V (1) <= 1.0 + Tol,
                     "monotone");
               end if;
               Previous := V (1);
               T := T + 0.01;
            end loop;
            Assert (Z < 1.0 or Previous > 0.99, "settles");
         end;
      end loop;
   end Constant_Loads;
   --  Given a load and its negative, when peaks are computed, then their bits agree.
   procedure Negation is
      Zetas : constant Load_Array := [0.0, 0.05, 1.5];
      P     : constant Load_Array :=
        [0.0, 0.4, 1.2, -0.3, 0.8, 0.1, -1.5, 0.2];
      Q     : Load_Array (P'Range);
   begin
      for I in P'Range loop
         Q (I) := -P (I);
      end loop;
      for Z of Zetas loop
         declare
            A : constant Peak_Result := Piecewise_Peak ((6.0, Z), 0.02, P);
            B : constant Peak_Result := Piecewise_Peak ((6.0, Z), 0.02, Q);
         begin
            Assert
              (A.Ok
               and then B.Ok
               and then Fixture_Replay.Same_Bits
                          (Long_Float (A.Value), Long_Float (B.Value)),
               "negation bits");
         end;
      end loop;
   end Negation;
   --  Given invalid inputs, when checked, then the first error wins without writes.
   procedure Invalid_Inputs is
      procedure Check
        (Name : String;
         Dt   : Real := 1.0;
         P    : Load_Array := [1.0, 2.0, 3.0];
         Init : Initial_State := [0.0, 0.0])
      is
         Output : History (1 .. 2) := [others => [others => 123.0]];
         S      : constant Status :=
           Piecewise_Exact ((2.0, 0.05), Dt, P, Init, Output);
      begin
         Assert
           (not S.Ok
            and then S.Failure.Kind = Invalid_Input
            and then Names.To_String (S.Failure.Name) = Name,
            "error " & Name);
         Assert
           (Names.To_String (S.Failure.Reason)
            = (if Name = "dt"
               then "must be finite and greater than 0"
               elsif Name = "out"
               then "must have at least one row per sample"
               elsif P'Length = 0
               then "must not be empty"
               else "must be finite"),
            "reason");
         for V of Output loop
            Assert (V = [123.0, 123.0, 123.0], "no writes");
         end loop;
      end Check;
      Bad_Steps : constant Load_Array := [0.0, -1.0, NaN, Inf, -Inf];
   begin
      for Dt of Bad_Steps loop
         Check ("dt", Dt, [1 .. 0 => 0.0], [NaN, NaN]);
         declare
            R : constant Peak_Result :=
              Piecewise_Peak ((2.0, 0.05), Dt, [1.0]);
         begin
            Assert
              (not R.Ok and then Names.To_String (R.Failure.Name) = "dt",
               "peak dt");
         end;
      end loop;
      Check ("p", P => [1 .. 0 => 0.0]);
      Check ("p", P => [1.0, NaN, 1.0]);
      Check ("p", P => [1.0, Inf], Init => [NaN, 0.0]);
      Check ("out");
      Check ("u0", Init => [NaN, 0.0]);
      Check ("v0", Init => [0.0, Inf]);
   end Invalid_Inputs;
   --  Given one sample, when advanced, then initial state and extra rows stay intact.
   procedure One_Sample is
      Output : History (-2 .. -1) := [others => [others => 9.0]];
      S      : constant Status :=
        Piecewise_Exact
          ((3.0, 0.2), 0.05, [7 .. 7 => 1.25], [0.4, -0.1], Output);
      R      : constant Peak_Result :=
        Piecewise_Peak ((3.0, 0.2), 0.05, [1.25]);
   begin
      Assert
        (S.Ok and then Output (-2) (1) = 0.4 and then Output (-2) (2) = -0.1,
         "initial");
      Assert
        (abs (Output (-2) (3)
              - (1.25 - 2.0 * Real'(0.6) * (-0.1) - 9.0 * Real'(0.4)))
         < 8.0 * Epsilon,
         "acceleration");
      Assert (Output (-1) = [9.0, 9.0, 9.0], "tail");
      Assert
        (R.Ok and then Fixture_Replay.Same_Bits (Long_Float (R.Value), 0.0),
         "rest peak");
   end One_Sample;
begin
   Replay;
   Constant_Loads;
   Negation;
   Invalid_Inputs;
   One_Sample;
end Piecewise_Tests;
