with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader;        use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Dynamics.Free;
with Ricemath_Dynamics.Newmark;

procedure Newmark_Tests is
   package Core is new Ricemath_Dynamics (Real);
   package Motion is new Core.Free;
   package N is new Core.Newmark;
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
      Count      : constant Natural := Natural (A (8));
      P          : constant Load_Array := Load (To_String (R (5)), Count);
      Short      : constant Boolean := To_String (R (3)) = "short_out";
      Out_Rows   : History (-3 .. Count - 4 - Boolean'Pos (Short)) :=
        [others => [others => 123.0]];
      S          : constant Status :=
        Newmark
          ((A (1), A (2)), A (3), A (4), A (5), P, [A (6), A (7)], Out_Rows);
      Expected   : constant String := To_String (R (7));
      Label_Text : constant String :=
        To_String (R (3)) & " " & To_String (R (6));
   begin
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
           Long_Float (Out_Rows (Index / 3 - 3) (Index mod 3 + 1));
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
      Average      : Boolean;
   begin
      for R of Data.Rows loop
         if To_String (R (1)) = "newmark" then
            Average := To_String (R (2)) = "average";
            Rows (Average) := Rows (Average) + 1;
            if To_String (R (7)) /= "-" then
               Errors (Average) := Errors (Average) + 1;
            end if;
            Replay_Row (R);
         end if;
      end loop;
      Assert (Rows (True) = 132 and Errors (True) = 6, "average coverage");
      Assert (Rows (False) = 108 and Errors (False) = 0, "linear coverage");
   end Replay;
   --  Given invalid inputs, when checked, then the first error wins without writes.
   procedure Invalid_Inputs is
      type Bad_Case is record
         Gamma, Beta, Dt : Real;
         P               : Load_Array (1 .. 2);
         Init            : Initial_State;
         Count, Size     : Natural;
         Name            : Names.Bounded_String;
      end record;
      Cases : constant array (Positive range <>) of Bad_Case :=
        [(0.5,
          0.25,
          0.01,
          [0.0, 0.0],
          [0.0, 0.0],
          0,
          1,
          Names.To_Bounded_String ("p")),
         (0.5,
          0.25,
          0.01,
          [0.0, 0.0],
          [0.0, 0.0],
          1,
          0,
          Names.To_Bounded_String ("out")),
         (0.5,
          0.0,
          0.01,
          [0.0, 0.0],
          [0.0, 0.0],
          1,
          1,
          Names.To_Bounded_String ("beta")),
         (NaN,
          0.0,
          0.0,
          [NaN, NaN],
          [NaN, NaN],
          0,
          0,
          Names.To_Bounded_String ("gamma")),
         (0.5,
          Inf,
          0.0,
          [0.0, 0.0],
          [0.0, 0.0],
          0,
          0,
          Names.To_Bounded_String ("beta")),
         (0.5,
          0.25,
          -0.01,
          [0.0, 0.0],
          [0.0, 0.0],
          1,
          1,
          Names.To_Bounded_String ("dt")),
         (0.5,
          0.25,
          0.01,
          [0.0, NaN],
          [0.0, 0.0],
          2,
          2,
          Names.To_Bounded_String ("p")),
         (0.5,
          0.25,
          0.01,
          [0.0, 0.0],
          [Inf, 0.0],
          1,
          1,
          Names.To_Bounded_String ("u0")),
         (0.5,
          0.25,
          0.01,
          [0.0, 0.0],
          [0.0, NaN],
          1,
          1,
          Names.To_Bounded_String ("v0"))];
   begin
      for C of Cases loop
         declare
            Output : History (1 .. C.Size) := [others => [others => 123.0]];
            S      : constant Status :=
              Newmark
                ((2.0, 0.1),
                 C.Gamma,
                 C.Beta,
                 C.Dt,
                 C.P (1 .. C.Count),
                 C.Init,
                 Output);
         begin
            Assert
              (not S.Ok
               and then S.Failure.Kind = Invalid_Input
               and then Names.To_String (S.Failure.Name)
                        = Names.To_String (C.Name),
               "error order");
            for V of Output loop
               Assert (V = [123.0, 123.0, 123.0], "no writes");
            end loop;
         end;
      end loop;
   end Invalid_Inputs;
   --  Given undamped motion, when stepped, then its energy stays constant.
   procedure Energy is
      P      : constant Load_Array (1 .. 1001) := [others => 0.0];
      Output : History (1 .. P'Length);
      S      : constant Status :=
        Newmark ((Tau, 0.0), 0.5, 0.25, 0.01, P, [1.0, 0.0], Output);
      E0     : constant Real := Tau * Tau / 2.0;
      Tol64  : constant Long_Float := 1.0E-12;
      Tol    : constant Real :=
        (if Real'Machine_Mantissa = 24
         then 4096.0 * Epsilon
         else Real (Tol64));
   begin
      Assert (S.Ok, "energy status");
      for V of Output loop
         Assert
           (abs (0.5 * V (2) * V (2) + 0.5 * Tau * Tau * V (1) * V (1) - E0)
            <= Tol * E0,
            "energy drift");
      end loop;
   end Energy;
   --  Given two step sizes, when halved, then displacement error falls by four.
   procedure Convergence is
      Sys     : constant Sdof := (3.0, 0.05);
      Exact   : constant Motion.State_Result :=
        Motion.Free_Response (Sys, 1.0, 0.0, 1.0);
      Sixth64 : constant Long_Float := 1.0 / 6.0;
      Betas   : constant Load_Array := [0.25, Real (Sixth64)];
      function At_Error (Dt : Real; Count : Natural; Beta : Real) return Real
      is
         P      : constant Load_Array (1 .. Count) := [others => 0.0];
         Output : History (1 .. Count);
         S      : constant Status :=
           Newmark (Sys, 0.5, Beta, Dt, P, [1.0, 0.0], Output);
      begin
         Assert (S.Ok, "convergence status");
         return abs (Output (Count) (1) - Exact.Value (1));
      end At_Error;
   begin
      Assert (Exact.Ok, "exact status");
      for Beta of Betas loop
         declare
            --  Coarser Float steps keep truncation error above roundoff.
            Dt    : constant Real :=
              (if Real'Machine_Mantissa = 24 then 0.125 else 0.02);
            Count : constant Natural :=
              (if Real'Machine_Mantissa = 24 then 8 else 50);
            Ratio : constant Real :=
              At_Error (Dt, Count + 1, Beta)
              / At_Error (Dt / 2.0, 2 * Count + 1, Beta);
         begin
            Assert (Ratio >= 3.5 and Ratio <= 4.5, "second order");
         end;
      end loop;
   end Convergence;
   --  Given one sample and arbitrary array origins, when stepped, then tail stays.
   procedure One_Sample is
      Output : History (-2 .. -1) := [others => [others => 99.0]];
      S      : constant Status :=
        Newmark
          ((2.0, 0.25), 0.5, 0.25, 0.01, [7 .. 7 => 7.0], [1.0, 2.0], Output);
   begin
      Assert
        (S.Ok and then Output (-2) = [1.0, 2.0, 1.0], "initial equilibrium");
      Assert (Output (-1) = [99.0, 99.0, 99.0], "tail");
   end One_Sample;
begin
   Replay;
   Invalid_Inputs;
   Energy;
   Convergence;
   One_Sample;
end Newmark_Tests;
