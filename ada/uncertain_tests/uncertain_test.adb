--  Replays tests/data/uncertain_reference.tsv through the uncertain overloads of
--  Ricemath_Dynamics_Uncertain. Each function that docs/uncertainty-scope.md marks as in scope
--  is called at least once, so a function without an uncertain form fails to compile, and a row
--  of the table whose function is not mapped fails at run time.
with Ada.Command_Line;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Numerics.Long_Elementary_Functions;
with Interfaces;
with Ricemath_Dynamics;
with Ricemath_Dynamics.Damping;
with Ricemath_Dynamics_Uncertain; use Ricemath_Dynamics_Uncertain;

procedure Uncertain_Test is
   package Plain is new Ricemath_Dynamics (Long_Float);
   package Plain_Damping is new Plain.Damping;
   use Plain_Damping;
   use type Interfaces.Integer_32;

   Table_Path : constant String :=
     (if Ada.Command_Line.Argument_Count >= 1
      then Ada.Command_Line.Argument (1)
      else "../tests/data/uncertain_reference.tsv");
   Max_Fields : constant := 8;
   type Numbers is array (1 .. Max_Fields) of Long_Float;

   Failures : Natural := 0;
   Rows     : Natural := 0;

   procedure Check (Ok : Boolean; What : String) is
   begin
      if not Ok then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & What);
      end if;
   end Check;

   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0E-9 * abs (B) + 1.0E-12);

   function Same (A, B : Long_Float) return Boolean
   is (A <= B and then B <= A);

   --  Splits a comma list of numbers.
   procedure Parse (Text : String; X : out Numbers; N : out Natural) is
      Start : Positive := Text'First;
   begin
      X := [others => 0.0];
      N := 0;
      for I in Text'First .. Text'Last + 1 loop
         if I = Text'Last + 1 or else Text (I) = ',' then
            N := N + 1;
            X (N) := Long_Float'Value (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
   end Parse;

   --  The uncertain call of a row. Unknown name: Known is False.
   function Call
     (Name : String; X : Numbers; S : Numbers; Known : out Boolean)
      return Uncertain_Result
   is
      M   : array (1 .. Max_Fields) of Measured;
      Sys : Measured_Sdof;
   begin
      Known := True;
      for I in M'Range loop
         M (I) := Measure (X (I), S (I));
      end loop;
      Sys := (Omega => M (1), Zeta => M (2));
      if Name = "rayleigh_coefficients" then
         return Rayleigh_Coefficients (M (1), M (2), M (3), M (4));
      elsif Name = "rayleigh_ratio" then
         return Rayleigh_Ratio (M (1), M (2), M (3));
      elsif Name = "zeta_from_decay_3" then
         return Zeta_From_Decay (M (1), M (2), 3);
      elsif Name = "zeta_from_half_power" then
         return Zeta_From_Half_Power (M (1), M (2));
      elsif Name = "cqc_correlation" then
         return Cqc_Correlation (M (1), M (2));
      elsif Name = "harmonic_response" then
         return Harmonic_Response (M (1), M (2));
      elsif Name = "resonance_peak" then
         return Resonance_Peak (M (1));
      elsif Name = "free_response" then
         return Free_Response (Sys, M (3), M (4), M (5));
      elsif Name = "step_response" then
         return Step_Response (Sys, M (3));
      elsif Name = "rectangular_pulse_response" then
         return Rectangular_Pulse_Response (Sys, M (3), M (4));
      elsif Name = "ramp_step_response" then
         return Ramp_Step_Response (Sys, M (3), M (4));
      elsif Name = "half_sine_pulse_response" then
         return Half_Sine_Pulse_Response (Sys, M (3), M (4));
      elsif Name = "triangular_pulse_response" then
         return Triangular_Pulse_Response (Sys, M (3), M (4));
      elsif Name = "sdof_new" then
         return Sdof_New (M (1), M (2));
      elsif Name = "sdof_from_period" then
         return Sdof_From_Period (M (1), M (2));
      elsif Name = "sdof_from_mass_stiffness" then
         return Sdof_From_Mass_Stiffness (M (1), M (2), M (3));
      elsif Name = "sdof_period" then
         return Sdof_Period (Sys);
      elsif Name = "sdof_damped_omega" then
         return Sdof_Damped_Omega (Sys);
      end if;
      Known := False;
      return
        (Count    => 1,
         Inputs   => 1,
         Status   => 0,
         Outputs  => [others => <>],
         Gradient => [others => [others => 0.0]]);
   end Call;

   procedure Replay_Row (Line : String) is
      T1          : constant Natural :=
        Ada.Strings.Fixed.Index (Line, "" & ASCII.HT);
      T2          : constant Natural :=
        Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T1 + 1);
      T3          : constant Natural :=
        Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T2 + 1);
      T4          : constant Natural :=
        Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T3 + 1);
      Name        : constant String := Line (Line'First .. T1 - 1);
      Idx         : constant Positive :=
        Positive'Value (Line (T1 + 1 .. T2 - 1)) + 1;
      X, S, G     : Numbers;
      N, K        : Natural;
      Ref         : Long_Float;
      Known       : Boolean;
      Known_Noisy : Boolean;
      Var         : Long_Float := 0.0;
   begin
      Parse (Line (T2 + 1 .. T3 - 1), X, N);
      Parse (Line (T4 + 1 .. Line'Last), G, K);
      Ref := Long_Float'Value (Line (T3 + 1 .. T4 - 1));
      --  At damping ratio 1 and above omega_d is on a seam: a noisy input
      --  there makes the output unavailable, so these rows are replayed exact.
      for I in 1 .. Max_Fields loop
         S (I) :=
           (if Name = "sdof_damped_omega" and then X (2) >= 1.0
            then 0.0
            else 1.0E-7 * Long_Float (I));
      end loop;
      declare
         Exact : constant Uncertain_Result :=
           Call (Name, X, [others => 0.0], Known);
         Noisy : constant Uncertain_Result := Call (Name, X, S, Known_Noisy);
      begin
         Check (Known and then Known_Noisy, "no uncertain form for " & Name);
         if not Known then
            return;
         end if;
         Rows := Rows + 1;
         Check (Ok (Exact) and then Ok (Noisy), Name & " status");
         Check (Close (Value (Exact.Outputs (Idx)), Ref), Name & " value");
         Check (Exact.Outputs (Idx).Std_Dev = 0.0, Name & " exact std_dev");
         Check
           (Same (Value (Exact.Outputs (Idx)), Value (Noisy.Outputs (Idx))),
            Name & " value bits");
         for I in 1 .. N loop
            Check (Close (Noisy.Gradient (Idx, I), G (I)), Name & " gradient");
            Var := Var + (G (I) * S (I))**2;
         end loop;
         Check
           (Close
              (Noisy.Outputs (Idx).Std_Dev,
               Ada.Numerics.Long_Elementary_Functions.Sqrt (Var)),
            Name & " std_dev");
         Check (Noisy.Outputs (Idx).Note = 0, Name & " note");
      end;
   end Replay_Row;

   procedure Replay is
      F : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Table_Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Replay_Row (Line);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
   end Replay;

   --  Calls each function in scope once: a missing overload is a compile error here.
   procedure Every_Function is
      A     : constant Measured := Measure (6.0, 0.001);
      B     : constant Measured := Measure (0.05, 0.0001);
      C     : constant Measured := Measure (1.5, 0.001);
      Sys   : constant Measured_Sdof := (Omega => A, Zeta => B);
      Count : Natural := 0;

      procedure Run (R : Uncertain_Result; What : String) is
      begin
         Count := Count + 1;
         Check (Ok (R) and then R.Outputs'Length >= 1, What);
      end Run;
   begin
      Run
        (Rayleigh_Coefficients (A, Measure (20.0), B, B),
         "rayleigh_coefficients");
      Run (Rayleigh_Ratio (B, B, A), "rayleigh_ratio");
      Run
        (Zeta_From_Decay (Measure (2.0, 0.01), Measure (1.0, 0.01), 3),
         "zeta_from_decay");
      Run
        (Zeta_From_Half_Power (Measure (5.0, 0.01), Measure (7.0, 0.01)),
         "half_power");
      Run (Cqc_Correlation (C, B), "cqc_correlation");
      Run (Harmonic_Response (B, C), "harmonic_response");
      Run (Resonance_Peak (B), "resonance_peak");
      Run (Free_Response (Sys, C, C, C), "free_response");
      Run (Step_Response (Sys, C), "step_response");
      Run
        (Rectangular_Pulse_Response (Sys, C, A), "rectangular_pulse_response");
      Run (Ramp_Step_Response (Sys, C, A), "ramp_step_response");
      Run (Half_Sine_Pulse_Response (Sys, C, A), "half_sine_pulse_response");
      Run (Triangular_Pulse_Response (Sys, C, A), "triangular_pulse_response");
      Run (Sdof_New (A, B), "sdof_new");
      Run (Sdof_From_Period (C, B), "sdof_from_period");
      Run (Sdof_From_Mass_Stiffness (A, A, B), "sdof_from_mass_stiffness");
      Run (Sdof_Period (Sys), "sdof_period");
      Run (Sdof_Damped_Omega (Sys), "sdof_damped_omega");
      Check (Count = 18, "18 functions in scope");
   end Every_Function;

   procedure Extra is
      Near        : constant Uncertain_Result :=
        Rayleigh_Ratio (Measure (0.5), Measure (0.002), Measure (0.001, 0.01));
      Plain_Ratio : constant Real_Result := Rayleigh_Ratio (0.5, 0.002, 0.001);
      Unavail     : constant Uncertain_Result :=
        Sdof_Damped_Omega
          ((Omega => Measure (2.0, 0.1), Zeta => Measure (1.0, 0.01)));
      Bad         : constant Uncertain_Result :=
        Rayleigh_Ratio (Measure (0.5, -1.0), Measure (0.002), Measure (3.0));
      Corr        : constant Matrix (1 .. 2, 1 .. 2) :=
        [[1.0, 0.5], [0.5, 1.0]];
      Half_Power  : constant Uncertain_Result :=
        Zeta_From_Half_Power (Measure (5.0, 0.1), Measure (7.0, 0.1));
      Linked      : constant Uncertain_Result :=
        Zeta_From_Half_Power (Measure (5.0, 0.1), Measure (7.0, 0.1), Corr);
   begin
      --  A plain call with plain literals compiles next to the uncertain call.
      Check (Ok (Near) and then Plain_Ratio.Ok, "near_limit status");
      Check (Kind (Near.Outputs (1)) = Near_Limit, "near_limit kind");
      Check (Input_Position (Near.Outputs (1)) = 3, "near_limit input");
      Check
        (Ada.Strings.Fixed.Index (Image (Near.Outputs (1)), "near_limit") = 1,
         "near_limit text");
      Check (Same (Value (Near.Outputs (1)), Plain_Ratio.Value), "plain bits");
      Check (not Ok (Unavail), "unavailable status");
      Check (Bad.Status mod 256 = Bad_Std_Dev, "negative std_dev error");
      Check (Ok (Half_Power) and then Ok (Linked), "correlation status");
      Check
        (Linked.Outputs (1).Std_Dev /= Half_Power.Outputs (1).Std_Dev,
         "correlation changes std_dev");
   end Extra;

begin
   Replay;
   Every_Function;
   Extra;
   Ada.Text_IO.Put_Line
     ("ada uncertain:"
      & Rows'Image
      & " rows,"
      & Failures'Image
      & " differences");
   if Failures > 0 or else Rows < 30 then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Uncertain_Test;
