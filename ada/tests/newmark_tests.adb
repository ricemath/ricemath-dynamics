with Ada.Strings.Fixed;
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
   --  Given MDOF oracle rows, when integrated, then values and errors agree.
   procedure Replay_Mdof is
      Path : constant String :=
        (if Real'Machine_Mantissa = 24
         then "newmark_mdof_f32.tsv"
         else "newmark_mdof.tsv");
      Data : constant Table := Read ("../tests/data/" & Path);
      Rows : Natural := 0;
   begin
      for R of Data.Rows loop
         declare
            A          : constant Load_Array := Split (To_String (R (4)));
            Dim        : constant Natural :=
              (if A (1) >= Real (Natural'Last)
               then Natural'Last
               else Natural (A (1)));
            M0         : constant Integer := 11;
            C0         : constant Integer := M0 + Integer (A (5));
            K0         : constant Integer := C0 + Integer (A (6));
            U0         : constant Integer := K0 + Integer (A (7));
            V0         : constant Integer := U0 + Integer (A (8));
            P0         : constant Integer := V0 + Integer (A (9));
            Work       : Load_Array (-2 .. Integer (A (3)) - 3) :=
              [others => 123.0];
            Output     : Load_Array (7 .. Integer (A (4)) + 6) :=
              [others => 123.0];
            S          : constant Status :=
              Newmark_Mdof
                (A (M0 .. C0 - 1),
                 A (C0 .. K0 - 1),
                 A (K0 .. U0 - 1),
                 Dim,
                 A (2),
                 A (P0 .. A'Last),
                 A (U0 .. V0 - 1),
                 A (V0 .. P0 - 1),
                 Work,
                 Output);
            Expected   : constant String := To_String (R (7));
            Label_Text : constant String := To_String (R (3));
         begin
            Rows := Rows + 1;
            Assert (S.Ok = (Expected = "-"), Label_Text & " status");
            if S.Ok then
               declare
                  Y     : constant Long_Float :=
                    Long_Float
                      (Output (7 + Integer'Value (To_String (R (6)))));
                  O     : constant Long_Float := Number (To_String (R (8)));
                  Scale : constant Long_Float := Number (To_String (R (9)));
                  K     : constant Long_Float := Number (To_String (R (10)));
               begin
                  Assert
                    (Fixture_Replay.Route_O
                       (Y, O, Scale, K, Long_Float (Epsilon)),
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
            elsif S.Failure.Kind = Invalid_Input then
               Assert
                 (Expected
                  = "InvalidInput:" & Names.To_String (S.Failure.Name),
                  Label_Text & " field");
            else
               Assert
                 (S.Failure.Kind = Not_Positive_Definite
                  and then Expected
                           = "NotPositiveDefinite:"
                             & Ada.Strings.Fixed.Trim
                                 (Natural'Image (S.Failure.Column),
                                  Ada.Strings.Both),
                  Label_Text & " pivot");
            end if;
            if not S.Ok then
               for Value of Output loop
                  Assert (Value = 123.0, Label_Text & " unchanged output");
               end loop;
            end if;
         end;
      end loop;
      Assert (Rows > 500, "MDOF replay coverage");
   end Replay_Mdof;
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
      procedure Check
        (Name  : String;
         Gamma : Real := 0.5;
         Beta  : Real := 0.25;
         Dt    : Real := 0.01;
         P     : Load_Array := [0.0];
         Init  : Initial_State := [0.0, 0.0];
         Size  : Natural := 1)
      is
         Output : History (1 .. Size) := [others => [others => 123.0]];
         S      : constant Status :=
           Newmark ((2.0, 0.1), Gamma, Beta, Dt, P, Init, Output);
      begin
         Assert
           (not S.Ok
            and then S.Failure.Kind = Invalid_Input
            and then Names.To_String (S.Failure.Name) = Name,
            "error order: " & Name);
         Assert
           (Names.To_String (S.Failure.Reason)
            = (if Name in "gamma" | "beta" | "dt"
               then "must be finite and greater than 0"
               elsif Name = "out"
               then "must have at least p.len() rows"
               elsif P'Length = 0
               then "must not be empty"
               else "must be finite"),
            "error text: " & Name);
         for V of Output loop
            Assert (V = [123.0, 123.0, 123.0], "no writes");
         end loop;
      end Check;
   begin
      Check ("p", P => [1 .. 0 => 0.0]);
      Check ("out", Size => 0);
      Check ("beta", Beta => 0.0);
      Check ("gamma", NaN, 0.0, 0.0, [1 .. 0 => 0.0], [NaN, NaN], 0);
      Check ("beta", Beta => Inf, Dt => 0.0, P => [1 .. 0 => 0.0], Size => 0);
      Check ("dt", Dt => -0.01);
      Check ("gamma", Gamma => 0.0);
      Check ("beta", Beta => -1.0);
      Check ("dt", Dt => Inf);
      Check ("dt", Dt => NaN);
      Check ("p", P => [0.0, NaN], Size => 2);
      Check ("u0", Init => [Inf, 0.0]);
      Check ("v0", Init => [0.0, NaN]);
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
        Motion.Free_Response
          (Sys, 1.0, 0.0, (if Real'Machine_Mantissa = 24 then 0.5 else 1.0));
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
            --  Float uses t=1/2, away from the displacement extremum at t=1.
            Dt    : constant Real :=
              (if Real'Machine_Mantissa = 24 then 0.0625 else 0.02);
            Count : constant Natural :=
              (if Real'Machine_Mantissa = 24 then 8 else 50);
            Ratio : constant Real :=
              At_Error (Dt, Count + 1, Beta)
              / At_Error (Dt / 2.0, 2 * Count + 1, Beta);
         begin
            Assert
              (Ratio >= 3.5 and Ratio <= 4.5,
               "second order "
               & Real'Image (Ratio)
               & Real'Image (Beta)
               & Integer'Image (Real'Machine_Mantissa));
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
   Replay_Mdof;
   Invalid_Inputs;
   Energy;
   Convergence;
   One_Sample;
end Newmark_Tests;
