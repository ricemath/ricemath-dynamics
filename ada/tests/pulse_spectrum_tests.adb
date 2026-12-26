with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader;        use Fixture_Reader;
with Fixture_Replay;        use Fixture_Replay;
with Ricemath_Dynamics.Central;
with Ricemath_Dynamics.Newmark;
with Ricemath_Dynamics.Piecewise;
with Ricemath_Dynamics.Pulse;
with Ricemath_Dynamics.Spectrum;

--  Replay of the rows of src/pulse.rs and src/spectrum.rs functions, and
--  ports of tests/pulse.rs and tests/spectrum.rs.

procedure Pulse_Spectrum_Tests is
   package Core is new Ricemath_Dynamics (Real);
   package C is new Core.Central;
   package N is new Core.Newmark;
   package PW is new Core.Piecewise;
   package P is new Core.Pulse;
   package S is new Core.Spectrum;
   use Core;
   use type C.State;
   use type N.State;
   use type PW.State;
   use type S.Row3;
   use type S.Row2;
   Records : constant Table := Read ("../tests/fixtures/records.tsv");

   function Split (Text : String) return S.Load_Array is
      V     : S.Load_Array (1 .. 6001);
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

   function Record_Values (Name : String; Count : Natural) return S.Load_Array
   is
   begin
      for R of Records.Rows loop
         if To_String (R (1)) = Name then
            return Split (To_String (R (2))) (1 .. Count);
         end if;
      end loop;
      return [1 .. 0 => 0.0];
   end Record_Values;

   --  Sdof::new of the Rust replay closure.
   function New_Sdof (Omega, Zeta : Real) return Sdof_Result is
   begin
      if not (Is_Finite (Omega) and then Omega > Zero) then
         return
           (Ok      => False,
            Failure => Invalid ("omega", "must be finite and greater than 0"));
      elsif Omega < Min_Positive then
         return
           (Ok      => False,
            Failure => Invalid ("omega", "must not be subnormal"));
      elsif not (Is_Finite (Zeta) and then Zeta >= Zero) then
         return
           (Ok      => False,
            Failure => Invalid ("zeta", "must be finite and not negative"));
      end if;
      return (Ok => True, Value => (Omega, Zeta));
   end New_Sdof;

   --  Compares one result with its row (routes O and X) or its error kind
   --  and input name.
   procedure Judge (Ok : Boolean; Failure : Error; Y : Real; R : Row) is
      Expected : constant String := To_String (R (7));
      Tag      : constant String :=
        To_String (R (1)) & " " & To_String (R (3)) & " " & To_String (R (6));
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
      Assert (Route_O (Long_Float (Y), Num (8), Num (9), Num (10), E), Tag);
      if To_String (R (11)) /= "-" then
         Assert
           (Route_X (Long_Float (Y), Num (11), Num (8), Num (9), Num (10), E),
            Tag & " X");
      end if;
   end Judge;

   procedure Judge_Pair (V : Pair_Result; R : Row) is
      Index : constant Natural := Natural'Value (To_String (R (6)));
   begin
      if V.Ok then
         Judge (True, Invalid ("", ""), V.Value (Index + 1), R);
      else
         Judge (False, V.Failure, Zero, R);
      end if;
   end Judge_Pair;

   --  Rows of cases.tsv: step_response, rectangular_pulse_response,
   --  ramp_step_response and response_spectrum.
   procedure Replay_Case (R : Row) is
      Name : constant String := To_String (R (1));
      A    : constant S.Load_Array := Split (To_String (R (4)));
      Sys  : constant Sdof_Result := New_Sdof (A (1), A (2));
   begin
      if Name = "response_spectrum" then
         declare
            N       : constant Natural := Natural (A (3));
            Ag      : constant S.Load_Array :=
              Record_Values (To_String (R (5)), N);
            Periods : constant S.Load_Array := [A (4)];
            Rows    : constant Natural :=
              (if To_String (R (3)) = "short_out" then 0 else 1);
            Output  : S.Row3_Array (1 .. Rows) := [others => [0.0, 0.0, 0.0]];
            Index   : constant Natural := Natural'Value (To_String (R (6)));
            St      : constant Status :=
              S.Response_Spectrum (Ag, A (1), A (2), Periods, Output);
         begin
            if St.Ok then
               Judge (True, Invalid ("", ""), Output (1) (Index + 1), R);
            else
               Judge (False, St.Failure, Zero, R);
            end if;
         end;
      elsif not Sys.Ok then
         Judge (False, Sys.Failure, Zero, R);
      elsif Name = "step_response" then
         Judge_Pair (P.Step_Response (Sys.Value, A (3)), R);
      elsif Name = "rectangular_pulse_response" then
         Judge_Pair
           (P.Rectangular_Pulse_Response (Sys.Value, A (3), A (4)), R);
      else
         Judge_Pair (P.Ramp_Step_Response (Sys.Value, A (3), A (4)), R);
      end if;
   end Replay_Case;

   procedure Replay_Cases is
      Path        : constant String :=
        (if Real'Machine_Mantissa = 24 then "cases_f32.tsv" else "cases.tsv");
      Data        : constant Table := Read ("../tests/fixtures/" & Path);
      type Counts is array (1 .. 4) of Natural;
      Rows, Errs  : Counts := [others => 0];
      Want_Rows   : constant Counts := [49, 97, 97, 53];
      Want_Errors : constant Counts := [1, 1, 1, 5];
      Slot        : Natural;
   begin
      for R of Data.Rows loop
         declare
            Name : constant String := To_String (R (1));
         begin
            Slot :=
              (if Name = "step_response"
               then 1
               elsif Name = "rectangular_pulse_response"
               then 2
               elsif Name = "ramp_step_response"
               then 3
               elsif Name = "response_spectrum"
               then 4
               else 0);
            if Slot > 0 then
               Rows (Slot) := Rows (Slot) + 1;
               if To_String (R (7)) /= "-" then
                  Errs (Slot) := Errs (Slot) + 1;
               end if;
               Replay_Case (R);
            end if;
         end;
      end loop;
      Assert (Rows = Want_Rows and Errs = Want_Errors, "case coverage");
   end Replay_Cases;

   function Near (A, B, Tol : Real) return Boolean
   is (Abs_Value (A - B) < Tol);

   --  Ports of the property tests of tests/pulse.rs.
   procedure Pulse_Properties is
      Zetas : constant array (1 .. 4) of Real := [0.0, 0.05, 1.0, 2.0];
   begin
      for Z of Zetas loop
         declare
            Sys : constant Sdof := (Two, Z);
         begin
            declare
               Starts : constant array (1 .. 5) of Pair_Result :=
                 [P.Step_Response (Sys, Zero),
                  P.Rectangular_Pulse_Response (Sys, Half, Zero),
                  P.Ramp_Step_Response (Sys, Half, Zero),
                  P.Half_Sine_Pulse_Response (Sys, Half, Zero),
                  P.Triangular_Pulse_Response (Sys, Half, Zero)];
            begin
               for V of Starts loop
                  Assert (V.Ok and then V.Value = [Zero, Zero], "rest start");
               end loop;
            end;
            declare
               A : constant Pair_Result :=
                 P.Rectangular_Pulse_Response (Sys, 1.0E6, 1.7);
               B : constant Pair_Result := P.Step_Response (Sys, 1.7);
            begin
               Assert
                 (A.Ok and then B.Ok and then A.Value = B.Value, "long pulse");
            end;
            declare
               Tr : constant Real := 1.0E-6 * Tau / Sys.Omega;
               A  : constant Pair_Result :=
                 P.Ramp_Step_Response (Sys, Tr, 1.7);
               B  : constant Pair_Result := P.Step_Response (Sys, 1.7);
            begin
               Assert
                 (A.Ok
                  and then B.Ok
                  and then Near (A.Value (1), B.Value (1), 1.0E-4)
                  and then Near (A.Value (2), B.Value (2), 1.0E-4),
                  "short ramp");
            end;
         end;
      end loop;
      declare
         Sys : constant Sdof := (3.0, 0.0);
         V   : constant Pair_Result := P.Step_Response (Sys, Pi / Sys.Omega);
      begin
         Assert
           (V.Ok
            and then Near (V.Value (1), 2.0, 1.0E-4)
            and then Abs_Value (V.Value (2)) < 1.0E-4,
            "undamped overshoot");
      end;
   end Pulse_Properties;

   procedure Expect (V : Pair_Result; Name : String) is
   begin
      Assert
        (not V.Ok
         and then V.Failure.Kind = Invalid_Input
         and then Names.To_String (V.Failure.Name) = Name,
         "error name " & Name);
   end Expect;

   --  The input errors of tests/pulse.rs, in the order td/tr, then t.
   procedure Pulse_Errors is
      Sys : constant Sdof := (Two, Half);
      Bad : constant array (1 .. 5) of Real :=
        [-One,
         Zero,
         Real (Number ("nan")),
         Real (Number ("inf")),
         Real (Number ("-inf"))];
   begin
      for X of Bad loop
         Expect (P.Rectangular_Pulse_Response (Sys, X, -One), "td");
         Expect (P.Ramp_Step_Response (Sys, X, -One), "tr");
         Expect (P.Half_Sine_Pulse_Response (Sys, X, -One), "td");
         Expect (P.Triangular_Pulse_Response (Sys, X, -One), "td");
      end loop;
      Expect (P.Step_Response (Sys, -One), "t");
      Expect (P.Rectangular_Pulse_Response (Sys, One, -One), "t");
      Expect (P.Ramp_Step_Response (Sys, One, Bad (3)), "t");
   end Pulse_Errors;

   --  Input errors of tests/spectrum.rs: the first invalid argument is named.
   procedure Spectrum_Errors is
      Ag      : constant S.Load_Array := [0.0, 1.0];
      Periods : constant S.Load_Array := [1.0];
      Empty   : constant S.Load_Array (1 .. 0) := [];
      Out_3   : S.Row3_Array (1 .. 1) := [others => [7.0, 7.0, 7.0]];
      None    : S.Row3_Array (1 .. 0) := [];
      Work    : S.Row3_Array (1 .. 2) := [others => [0.0, 0.0, 0.0]];
      Out_2   : S.Row2_Array (1 .. 1) := [others => [0.0, 0.0]];
      No_Work : S.Row3_Array (1 .. 1) := [others => [0.0, 0.0, 0.0]];
      No_Out  : S.Row2_Array (1 .. 0) := [];
      procedure Named (St : Status; Name : String) is
      begin
         Assert
           (not St.Ok and then Names.To_String (St.Failure.Name) = Name,
            "spectrum error " & Name);
      end Named;
   begin
      Named (S.Response_Spectrum (Empty, 1.0, 0.0, Periods, Out_3), "ag");
      Named (S.Response_Spectrum (Ag, 0.0, 0.0, Periods, Out_3), "dt");
      Named (S.Response_Spectrum (Ag, 1.0, -1.0, Periods, Out_3), "zeta");
      Named (S.Response_Spectrum (Ag, 1.0, 0.0, Empty, Out_3), "periods");
      Named (S.Response_Spectrum (Ag, 1.0, 0.0, Periods, None), "out");
      Assert (Out_3 (1) = [7.0, 7.0, 7.0], "error leaves out");
      Named
        (S.Response_Spectrum_Total (Ag, 1.0, 0.0, Periods, No_Work, Out_2),
         "work");
      Named
        (S.Response_Spectrum_Total (Ag, 1.0, 0.0, Periods, Work, No_Out),
         "out");
   end Spectrum_Errors;

   --  A record at rest gives zero rows; the total spectrum agrees with a
   --  direct one-period call.
   procedure Spectrum_Rest is
      Ag      : constant S.Load_Array := [0.0, 0.0, 0.0];
      Periods : constant S.Load_Array := [0.5, 1.0];
      Out_3   : S.Row3_Array (1 .. 3) := [others => [9.0, 9.0, 9.0]];
      Work    : S.Row3_Array (1 .. 3) := [others => [0.0, 0.0, 0.0]];
      Out_2   : S.Row2_Array (1 .. 2) := [others => [9.0, 9.0]];
      St      : constant Status :=
        S.Response_Spectrum (Ag, 0.1, 0.05, Periods, Out_3);
   begin
      Assert (St.Ok, "rest ok");
      Assert
        (Out_3 (1) = [0.0, 0.0, 0.0] and Out_3 (2) = [0.0, 0.0, 0.0],
         "rest rows");
      Assert (Out_3 (3) = [9.0, 9.0, 9.0], "spare row kept");
      Assert
        (S.Response_Spectrum_Total (Ag, 0.1, 0.05, Periods, Work, Out_2).Ok
         and then Out_2 (2) = [0.0, 0.0],
         "total at rest");
   end Spectrum_Rest;

   procedure Omega_Square_Overflow is
      Omegas     : constant S.Load_Array :=
        (if Real'Machine_Mantissa = 24
         then [Real (Long_Float'(1.0E20)), Real (Long_Float'(3.0E38))]
         else [Real (Long_Float'(1.0E160)), Real (Long_Float'(1.0E300))]);
      Dt         : constant Real := From_F64 (0.01);
      Zeta       : constant Real := From_F64 (0.05);
      Gamma      : constant Real := From_F64 (0.5);
      Beta       : constant Real := From_F64 (0.25);
      P_Load_N   : constant N.Load_Array := [One, Half, Zero];
      P_Load_C   : constant C.Load_Array := [One, Half, Zero];
      P_Load_PW  : constant PW.Load_Array := [One, Half, Zero];
      P_Load_S   : constant S.Load_Array := [One, Half, Zero];
      Mark_N     : constant N.State := [9.0, 9.0, 9.0];
      Mark_C     : constant C.State := [9.0, 9.0, 9.0];
      Mark_PW    : constant PW.State := [9.0, 9.0, 9.0];
      Mark_S     : constant S.Row3 := [9.0, 9.0, 9.0];
   begin
      for W of Omegas loop
         Assert
           (Is_Finite (W) and then not Is_Finite (W * W),
            "omega must overflow");
         declare
            Sys    : constant Sdof := (Omega => W, Zeta => Zeta);
            Small  : constant Real := One / (W * From_F64 (4.0));
            Out_N  : N.History (1 .. 3) := [others => Mark_N];
            Out_C  : C.History (1 .. 3) := [others => Mark_C];
            Out_PW : PW.History (1 .. 3) := [others => Mark_PW];
            Out_S  : S.Row3_Array (1 .. 1) := [others => Mark_S];
            St_N   : constant Status :=
              N.Newmark (Sys, Gamma, Beta, Dt, P_Load_N, [One, -One], Out_N);
            St_C1  : constant C.Step_Result :=
              C.Central_Difference (Sys, Dt, P_Load_C, [One, -One], Out_C);
            St_C2  : constant C.Step_Result :=
              C.Central_Difference (Sys, Small, P_Load_C, [One, -One], Out_C);
            St_PW  : constant Status :=
              PW.Piecewise_Exact (Sys, Dt, P_Load_PW, [One, -One], Out_PW);
            Pk     : constant PW.Peak_Result :=
              PW.Piecewise_Peak (Sys, Dt, P_Load_PW);
            St_S   : constant Status :=
              S.Response_Spectrum (P_Load_S, Dt, Zeta, [Tau / W], Out_S);
         begin
            Assert
              (not St_N.Ok
               and then St_N.Failure.Kind = Invalid_Input
               and then Names.To_String (St_N.Failure.Name) = "omega",
               "newmark omega overflow");
            Assert (Out_N (1) = Mark_N, "newmark preserves out");

            Assert
              (not St_C1.Ok and then St_C1.Failure.Kind = Unstable,
               "central dt unstable");
            Assert (Out_C (1) = Mark_C, "central dt preserves out");

            if Small = Zero then
               Assert
                 (not St_C2.Ok
                  and then St_C2.Failure.Kind = Invalid_Input
                  and then Names.To_String (St_C2.Failure.Name) = "dt",
                  "central small dt zero");
            else
               Assert
                 (not St_C2.Ok
                  and then St_C2.Failure.Kind = Invalid_Input
                  and then Names.To_String (St_C2.Failure.Name) = "omega",
                  "central small dt omega overflow");
            end if;
            Assert (Out_C (1) = Mark_C, "central small preserves out");

            Assert
              (not St_PW.Ok
               and then St_PW.Failure.Kind = Invalid_Input
               and then Names.To_String (St_PW.Failure.Name) = "omega",
               "piecewise_exact omega overflow");
            Assert (Out_PW (1) = Mark_PW, "piecewise_exact preserves out");

            Assert
              (not Pk.Ok
               and then Pk.Failure.Kind = Invalid_Input
               and then Names.To_String (Pk.Failure.Name) = "omega",
               "piecewise_peak omega overflow");

            Assert
              (not St_S.Ok
               and then St_S.Failure.Kind = Invalid_Input
               and then Names.To_String (St_S.Failure.Name) = "omega",
               "response_spectrum omega overflow");
            Assert (Out_S (1) = Mark_S, "response_spectrum preserves out");
         end;
      end loop;
   end Omega_Square_Overflow;

begin
   Replay_Cases;
   Pulse_Properties;
   Pulse_Errors;
   Spectrum_Errors;
   Spectrum_Rest;
   Omega_Square_Overflow;
end Pulse_Spectrum_Tests;
