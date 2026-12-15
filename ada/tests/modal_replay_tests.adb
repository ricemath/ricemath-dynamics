with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader;        use Fixture_Reader;
with Fixture_Replay;        use Fixture_Replay;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Dynamics.Modal;

--  Replay of the rows of src/modal.rs functions, and ports of tests/modal.rs.

procedure Modal_Replay_Tests is
   package Core is new Ricemath_Dynamics (Real);
   package M is new Core.Modal;
   use Core;
   use M;
   function Cos (X : Long_Float) return Long_Float
   is (Ada.Numerics.Long_Elementary_Functions.Cos (X));
   Records : constant Table := Read ("../tests/fixtures/records.tsv");
   Inf     : constant Real := Real (Number ("inf"));
   NaN     : constant Real := Real (Number ("nan"));

   function Split (S : String) return Vector is
      V     : Vector (1 .. 6001);
      Count : Natural := 0;
      Start : Positive := S'First;
   begin
      if S'Length = 0 then
         return [1 .. 0 => 0.0];
      end if;
      for I in S'First .. S'Last + 1 loop
         if I > S'Last or else S (I) = ',' then
            Count := Count + 1;
            V (Count) := Real (Number (S (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      return V (1 .. Count);
   end Split;

   function Record_Values (Name : String; Count : Natural) return Vector is
   begin
      for R of Records.Rows loop
         if To_String (R (1)) = Name then
            return Split (To_String (R (2))) (1 .. Count);
         end if;
      end loop;
      return [1 .. 0 => 0.0];
   end Record_Values;

   function Count_Of (V : Real) return Natural
   is (if V >= 0.0 and then V < 1.0E6 then Natural (V) else 0);

   --  Compares one result with its row (routes O and X) or its error.
   procedure Judge (S : Status; Y : Real; R : Row) is
      Expected : constant String := To_String (R (7));
      Tag      : constant String :=
        To_String (R (1)) & " " & To_String (R (3)) & " " & To_String (R (6));
      function Num (I : Positive) return Long_Float
      is (Number (To_String (R (I))));
      E        : constant Long_Float := Long_Float (Epsilon);
   begin
      Assert (S.Ok = (Expected = "-"), Tag & " kind");
      if not S.Ok then
         Assert
           (S.Failure.Kind = Invalid_Input
            and then "InvalidInput:" & Names.To_String (S.Failure.Name)
                     = Expected,
            Tag & " name");
         return;
      end if;
      Assert (Route_O (Long_Float (Y), Num (8), Num (9), Num (10), E), Tag);
      if To_String (R (11)) /= "-" then
         Assert
           (Route_X (Long_Float (Y), Num (11), Num (8), Num (9), Num (10), E),
            Tag & " X");
      end if;
   end Judge;

   function To_Status (Value : Real_Result) return Status
   is (if Value.Ok
       then (Ok => True)
       else (Ok => False, Failure => Value.Failure));

   --  One row of cases.tsv: participation, srss, cqc_correlation or cqc.
   procedure Replay_Case (R : Row) is
      Name  : constant String := To_String (R (1));
      A     : constant Vector := Split (To_String (R (4)));
      Index : constant Natural := Natural'Value (To_String (R (6)));
   begin
      if Name = "participation" then
         declare
            N : constant Natural := Count_Of (A (1));
            P : constant Pair_Result :=
              Participation
                (A (2 .. 1 + N * N),
                 N,
                 A (2 + N * N .. 1 + N * N + N),
                 A (2 + N * N + N .. 1 + N * N + 2 * N));
         begin
            Judge
              ((if P.Ok
                then (Ok => True)
                else (Ok => False, Failure => P.Failure)),
               (if P.Ok then P.Value (Index + 1) else Zero),
               R);
         end;
      elsif Name = "srss" then
         declare
            V : constant Real_Result := Srss (A);
         begin
            Judge (To_Status (V), (if V.Ok then V.Value else Zero), R);
         end;
      elsif Name = "cqc_correlation" then
         declare
            V : constant Real_Result := Cqc_Correlation (A (1), A (2));
         begin
            Judge (To_Status (V), (if V.Ok then V.Value else Zero), R);
         end;
      else
         declare
            N : constant Natural := Count_Of (A (2));
            V : constant Real_Result :=
              Cqc (A (3 .. 2 + N), A (3 + N .. 2 + 2 * N), A (1));
         begin
            Judge (To_Status (V), (if V.Ok then V.Value else Zero), R);
         end;
      end if;
   end Replay_Case;

   procedure Replay_Cases is
      Path         : constant String :=
        (if Real'Machine_Mantissa = 24 then "cases_f32.tsv" else "cases.tsv");
      Data         : constant Table := Read ("../tests/fixtures/" & Path);
      type Counts is array (1 .. 4) of Natural;
      Rows, Errors : Counts := [others => 0];
      Want_Rows    : constant Counts := [24, 8, 20, 7];
      Want_Errors  : constant Counts := [2, 2, 2, 3];
      Slot         : Natural;
   begin
      for R of Data.Rows loop
         Slot :=
           (if To_String (R (1)) = "participation"
            then 1
            elsif To_String (R (1)) = "srss"
            then 2
            elsif To_String (R (1)) = "cqc_correlation"
            then 3
            elsif To_String (R (1)) = "cqc"
            then 4
            else 0);
         if Slot > 0 then
            Rows (Slot) := Rows (Slot) + 1;
            if To_String (R (7)) /= "-" then
               Errors (Slot) := Errors (Slot) + 1;
            end if;
            Replay_Case (R);
         end if;
      end loop;
      Assert (Rows = Want_Rows and Errors = Want_Errors, "case coverage");
   end Replay_Cases;

   --  Rows of tests/data/modal_frf.tsv; the short cases cut one slice.
   procedure Replay_Frf is
      Path  : constant String :=
        (if Real'Machine_Mantissa = 24
         then "../tests/data/modal_frf_f32.tsv"
         else "../tests/data/modal_frf.tsv");
      Data  : constant Table := Read (Path);
      Count : Natural := 0;
   begin
      for R of Data.Rows loop
         declare
            A      : constant Vector := Split (To_String (R (4)));
            Case_N : constant String := To_String (R (3));
            N      : constant Natural := Count_Of (A (1));
            K      : constant Natural := Natural'Max (N, 1);
            Cut_E  : constant Natural := Boolean'Pos (Case_N = "short_e");
            Cut_P  : constant Natural := Boolean'Pos (Case_N = "short_phi");
            Cut_L  : constant Natural := Boolean'Pos (Case_N = "short_load");
            Cut_O  : constant Natural := Boolean'Pos (Case_N = "short_out");
            E      : constant Vector := A (4 .. 3 + K - Cut_E);
            Phi    : constant Vector := A (4 + K .. 3 + K + K * K - Cut_P);
            Gamma  : constant Vector := A (4 + K + K * K .. 3 + 2 * K + K * K);
            Load   : constant Vector :=
              A (4 + 2 * K + K * K .. 3 + 3 * K + K * K - Cut_L);
            Output : Pair_Array (1 .. (1 - Cut_O) * (N + 1)) :=
              [others => [1.0, 1.0]];
            S      : Status;
            Index  : constant Natural := Natural'Value (To_String (R (6)));
            Y      : Real := Zero;
         begin
            Count := Count + 1;
            if To_String (R (1)) = "modal_force_frf" then
               S := Modal_Force_Frf (E, Phi, N, A (2), Load, A (3), Output);
            else
               S := Modal_Ground_Frf (E, Phi, N, Gamma, A (2), A (3), Output);
            end if;
            if S.Ok then
               Y := Output (1 + Index / 2) (Index mod 2 + 1);
               Assert
                 (Cut_O = 1 or else Output (N + 1) = [1.0, 1.0], "tail kept");
            else
               for P of Output loop
                  Assert (P = [1.0, 1.0], "error leaves out");
               end loop;
            end if;
            Judge (S, Y, R);
         end;
      end loop;
      Assert (Count > 20, "frf rows");
   end Replay_Frf;

   --  The mode count m of Len = m + m*m + m values.
   function Stored (Len : Natural) return Natural is
   begin
      for M in 1 .. 15 loop
         if M * (M + 2) = Len then
            return M;
         end if;
      end loop;
      return 1;
   end Stored;

   --  Rows of tests/data/modal_history.tsv.
   procedure Replay_History is
      Path                   : constant String :=
        (if Real'Machine_Mantissa = 24
         then "../tests/data/modal_history_f32.tsv"
         else "../tests/data/modal_history.tsv");
      Data                   : constant Table := Read (Path);
      Value_Rows, Error_Rows : Natural := 0;
   begin
      for R of Data.Rows loop
         declare
            A       : constant Vector := Split (To_String (R (4)));
            Case_N  : constant String := To_String (R (3));
            N       : constant Natural := Count_Of (A (1));
            Dof     : constant Natural := Count_Of (A (2));
            Samples : constant Natural := Count_Of (A (5));
            Len     : constant Natural := Stored (A'Length - 5);
            Cut     : constant Natural := 1;
            function Cut_If (Label : String) return Natural
            is (if Case_N = "short_" & Label then Cut else 0);
            E       : constant Vector := A (6 .. 5 + Len - Cut_If ("omega2"));
            Phi     : constant Vector :=
              A (6 + Len .. 5 + Len + Len * Len - Cut_If ("phi"));
            Gamma   : constant Vector :=
              A
                (6
                 + Len
                 + Len * Len
                 .. 5 + 2 * Len + Len * Len - Cut_If ("gamma"));
            Ag      : Vector := Record_Values (To_String (R (5)), Samples);
            Work    :
              Work_Array (1 .. Natural'Max (Samples, 1) - Cut_If ("work"));
            Output  : Vector (1 .. Natural'Max (Samples, 1) - Cut_If ("out"));
            S       : Status;
            Y       : Real := Zero;
         begin
            if Case_N = "nan_ag" then
               Ag (2) := NaN;
            end if;
            S :=
              Modal_Time_History
                (E, Phi, N, Gamma, A (3), Ag, A (4), Dof, Work, Output);
            if S.Ok then
               Y := Output (1 + Natural'Value (To_String (R (6))));
               Value_Rows := Value_Rows + 1;
            else
               Error_Rows := Error_Rows + 1;
            end if;
            Judge (S, Y, R);
         end;
      end loop;
      Assert (Value_Rows = 120 and Error_Rows = 17, "history coverage");
   end Replay_History;

   --  Ports of the tests of tests/modal.rs that need no fixture.
   procedure Port_Tests is
      Tol         : constant Real := 64.0 * Epsilon;
      procedure Named (S : Status; Name : String) is
      begin
         Assert
           (not S.Ok and then Names.To_String (S.Failure.Name) = Name, Name);
      end Named;
      procedure Named (V : Real_Result; Name : String) is
      begin
         Named (To_Status (V), Name);
      end Named;
      function Part (Mm : Vector; N : Natural; P, I : Vector) return Status is
         V : constant Pair_Result := Participation (Mm, N, P, I);
      begin
         return
           (if V.Ok
            then (Ok => True)
            else (Ok => False, Failure => V.Failure));
      end Part;
      None        : constant Vector (1 .. 0) := [others => 0.0];
      Zetas       : constant Vector := [0.02, 0.2];
      Betas       : constant Vector := [0.01, 0.5, 0.99, 2.0, 10.0];
      Nonpositive : constant Vector := [0.0, -1.0];
      Bads        : constant Vector := [NaN, Inf, -Inf];
      One_Mass    : constant Pair_Result :=
        Participation ([2.0], 1, [1.0], [1.0]);
   begin
      Assert (One_Mass.Ok and then One_Mass.Value = [1.0, 2.0], "example");
      Assert (Srss ([3.0, 4.0]).Value = 5.0, "srss example");
      Assert (Cqc ([3.0], [2.0], 0.05).Value = 3.0, "cqc example");
      Assert
        (Cqc_Correlation (1.0, 0.05).Value = 1.0
         and Cqc_Correlation (1.0, 0.2).Value = 1.0,
         "correlation at one");
      for Zeta of Zetas loop
         for Beta of Betas loop
            Assert
              (abs (Cqc_Correlation (Beta, Zeta).Value
                    - Cqc_Correlation (1.0 / Beta, Zeta).Value)
               < 1.0E3 * Tol,
               "reciprocity");
         end loop;
      end loop;
      Assert
        (abs (Cqc ([3.0, -4.0], [1.0, 10.0], 0.02).Value
              - Srss ([3.0, -4.0]).Value)
         < 1.0E-3,
         "separated modes");
      Assert (Is_Finite (Srss ([1.0E20, 1.0E20]).Value), "srss scaled");
      Assert
        (Is_Finite (Cqc ([1.0E20, 1.0E20], [1.0, 2.0], 0.05).Value),
         "cqc scaled");
      Assert (Srss ([1.0E-25, 1.0E-25]).Value > 0.0, "srss tiny");
      Assert (Srss ([0.0, 0.0]).Value = 0.0, "srss zero");
      Assert (Cqc ([0.0, 0.0], [1.0, 2.0], 0.05).Value = 0.0, "cqc zero");
      Assert (Cqc ([1.0, -1.0], [2.0, 2.0], 0.05).Value = 0.0, "cqc cancel");
      for B of Bads loop
         Named (Srss ([B]), "r");
         Named (Cqc ([B], [0.0], 0.0), "r");
         Named (Cqc_Correlation (B, 0.0), "beta");
         Named (Cqc_Correlation (1.0, B), "zeta");
         Named (Cqc ([0.0], [B], 0.0), "omega");
         Named (Part ([B], 1, [0.0], [0.0]), "m");
         Named (Part ([1.0], 1, [B], [0.0]), "phi");
         Named (Part ([1.0], 1, [1.0], [B]), "iota");
      end loop;
      Named (Part (None, 0, None, None), "n");
      Named (Part (None, 1, None, None), "m");
      Named (Part ([1.0], 1, None, None), "phi");
      Named (Part ([1.0], 1, [1.0], None), "iota");
      Named (Part ([-1.0], 1, [1.0], [1.0]), "phi");
      Named (Srss (None), "r");
      Named (Cqc ([0.0], None, 0.0), "omega");
      Named (Cqc ([0.0], [1.0, 2.0], 0.0), "omega");
      for Bad of Nonpositive loop
         Named (Cqc_Correlation (Bad, 0.0), "beta");
         Named (Cqc_Correlation (1.0, Bad), "zeta");
         Named (Cqc ([0.0], [Bad], 0.0), "omega");
         Named (Cqc ([0.0], [1.0], Bad), "zeta");
      end loop;
   end Port_Tests;

   --  Given one mode and a constant ground acceleration, then u = 1 - cos(2t).
   procedure History_Example is
      Work : Work_Array (1 .. 3);
      Out3 : Vector (1 .. 3) := [others => 7.0];
      S    : constant Status :=
        Modal_Time_History
          ([4.0],
           [1.0],
           1,
           [1.0],
           0.0,
           [-4.0, -4.0, -4.0],
           0.1,
           0,
           Work,
           Out3);
      Bad  : constant Status :=
        Modal_Time_History
          ([4.0],
           [1.0],
           1,
           [1.0],
           0.0,
           [-4.0, -4.0, -4.0],
           0.1,
           1,
           Work,
           Out3);
   begin
      Assert (S.Ok, "history ok");
      Assert (abs (Out3 (3) - (1.0 - Real (Cos (0.4)))) < 1.0E-6, "u(2)");
      Assert
        (not Bad.Ok and then Names.To_String (Bad.Failure.Name) = "dof",
         "dof error");
   end History_Example;
begin
   Replay_Cases;
   Port_Tests;
   History_Example;
   Replay_Frf;
   Replay_History;
end Modal_Replay_Tests;
