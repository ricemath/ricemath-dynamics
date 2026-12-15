pragma Ada_2022;

with Ada.Characters.Handling; use Ada.Characters.Handling;
with Ada.Strings.Unbounded;   use Ada.Strings.Unbounded;
with AUnit.Assertions;        use AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Dynamics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Dynamics.Free;
with Ricemath_Dynamics.Damping;
with Ricemath_Dynamics.Harmonic;
with Ricemath_Dynamics.Modes;

--  Replay of the fixture rows of damping, harmonic and modes, and ports of
--  the Rust tests of these modules.

procedure Modal_Tests is
   package Core is new Ricemath_Dynamics (Real);
   package Motion is new Core.Free;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Damp is new Core.Damping;
   package Harm is new Core.Harmonic;
   package Mod_P is new Core.Modes;
   use Core;
   use type Damp.Pair;
   use Fixture_Reader;
   type Values is array (Positive range <>) of Real;
   NaN : constant Real := Real (Number ("nan"));
   Inf : constant Real := Real (Number ("inf"));

   function Split (S : String) return Values is
      V     : Values (1 .. 200);
      N     : Natural := 0;
      Start : Positive := S'First;
   begin
      for I in S'First .. S'Last + 1 loop
         if I > S'Last or else S (I) = ',' then
            N := N + 1;
            V (N) := Real (Number (S (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      return V (1 .. N);
   end Split;

   type Outcome (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Count : Natural;
            Items : Values (1 .. 64);

         when False =>
            Failure : Error;
      end case;
   end record;

   function Fail (E : Error) return Outcome
   is (Ok => False, Failure => E);

   function Make (V : Values) return Outcome is
      O : Outcome := (Ok => True, Count => V'Length, Items => [others => 0.0]);
   begin
      O.Items (1 .. V'Length) := V;
      return O;
   end Make;

   --  Given solved modes, when projected, then M and K are diagonal.
   procedure Identities (K, M, Om, Phi : Mod_P.Vector; N : Natural) is
      Mass, Stiffness, Term, Diagonal : Real;
   begin
      for J in 0 .. N - 1 loop
         for L in 0 .. N - 1 loop
            Mass := 0.0;
            Stiffness := 0.0;
            for R in 0 .. N - 1 loop
               for C in 0 .. N - 1 loop
                  Term := Phi (J * N + R + 1) * Phi (L * N + C + 1);
                  Mass := Mass + Term * M (M'First + R * N + C);
                  Stiffness := Stiffness + Term * K (K'First + R * N + C);
               end loop;
            end loop;
            Diagonal := (if J = L then 1.0 else 0.0);
            Assert
              (abs (Mass - Diagonal) < 256.0 * Epsilon, "mass orthogonality");
            Assert
              (abs (Stiffness - Diagonal * Om (J + 1))
               < 256.0 * Epsilon * abs Om (J + 1),
               "stiffness orthogonality");
         end loop;
      end loop;
   end Identities;

   function Evaluate_Modes (R : Row; A : Values) return Outcome is
   begin
      declare
         N     : constant Natural := Natural (A (1));
         NN    : constant Natural := N * N;
         Short : constant Boolean := To_String (R (3)) = "short_work";
         K     : constant Values :=
           (if A'Length >= 1 + NN then A (2 .. 1 + NN) else A (1 .. 0));
         M     : constant Values :=
           (if A'Length >= 1 + 2 * NN
            then A (2 + NN .. 1 + 2 * NN)
            else A (1 .. 0));
         Om    : Mod_P.Vector (1 .. N) := [others => 0.0];
         Phi   : Mod_P.Vector (1 .. NN) := [others => 0.0];
         Work  : Mod_P.Vector (1 .. 3 * NN - Boolean'Pos (Short)) :=
           [others => 0.0];
         S     : constant Mod_P.Status :=
           Mod_P.Modes (Mod_P.Vector (K), Mod_P.Vector (M), N, Om, Phi, Work);
         Out_V : Values (1 .. N + NN);
      begin
         if not S.Ok then
            return Fail (S.Failure);
         end if;
         if To_String (R (3)) = "shear3" then
            Identities (Mod_P.Vector (K), Mod_P.Vector (M), Om, Phi, N);
         end if;
         Out_V (1 .. N) := Values (Om);
         Out_V (N + 1 .. N + NN) := Values (Phi);
         return Make (Out_V);
      end;
   end Evaluate_Modes;

   function Evaluate (R : Row) return Outcome is
      Name : constant String := To_String (R (1));
      A    : constant Values := Split (To_String (R (4)));
   begin
      if Name = "rayleigh_coefficients" then
         declare
            X : constant Damp.Pair_Result :=
              Damp.Rayleigh_Coefficients (A (1), A (2), A (3), A (4));
         begin
            return
              (if X.Ok then Make (Values (X.Value)) else Fail (X.Failure));
         end;
      elsif Name = "rayleigh_ratio" then
         declare
            X : constant Damp.Real_Result :=
              Damp.Rayleigh_Ratio (A (1), A (2), A (3));
         begin
            return (if X.Ok then Make ([X.Value]) else Fail (X.Failure));
         end;
      elsif Name = "zeta_from_decay" then
         declare
            X : constant Damp.Real_Result :=
              Damp.Zeta_From_Decay (A (1), A (2), Natural (A (3)));
         begin
            return (if X.Ok then Make ([X.Value]) else Fail (X.Failure));
         end;
      elsif Name = "zeta_from_half_power" then
         declare
            X : constant Damp.Real_Result :=
              Damp.Zeta_From_Half_Power (A (1), A (2));
         begin
            return (if X.Ok then Make ([X.Value]) else Fail (X.Failure));
         end;
      elsif Name = "harmonic_response" then
         declare
            X : constant Harm.Response_Result :=
              Harm.Harmonic_Response (A (1), A (2));
         begin
            return
              (if X.Ok then Make (Values (X.Value)) else Fail (X.Failure));
         end;
      elsif Name = "resonance_peak" then
         declare
            X : constant Harm.Peak_Result := Harm.Resonance_Peak (A (1));
         begin
            return
              (if X.Ok then Make (Values (X.Value)) else Fail (X.Failure));
         end;
      end if;
      return Evaluate_Modes (R, A);
   end Evaluate;

   function Matrix_Evaluate (R : Row) return Outcome is
      Text        : constant String := To_String (R (4));
      type Blocks is array (1 .. 7) of Damp.Vector (1 .. 64);
      A           : Blocks := [others => [others => 0.0]];
      Len         : array (1 .. 7) of Natural := [others => 0];
      Start       : Positive := Text'First;
      Block       : Positive := 1;
      N           : constant Natural := Natural'Value (To_String (R (3)));
      Out_V, Work : Damp.Vector (1 .. N * N + 1) := [others => 0.0];
      S           : Damp.Status;
      Name        : constant String := To_String (R (1));
   begin
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = ';' then
            declare
               V : constant Values := Split (Text (Start .. I - 1));
            begin
               Len (Block) := V'Length;
               A (Block) (1 .. V'Length) := Damp.Vector (V);
            end;
            Start := I + 1;
            Block := Block + 1;
         end if;
      end loop;
      if Name = "rayleigh_damping_matrix" then
         S :=
           Damp.Rayleigh_Damping_Matrix
             (A (1) (1),
              A (1) (2),
              A (2) (1 .. Len (2)),
              A (3) (1 .. Len (3)),
              N,
              Out_V);
      elsif Name = "modal_damping_matrix" then
         S :=
           Damp.Modal_Damping_Matrix
             (A (2) (1 .. Len (2)),
              A (4) (1 .. Len (4)),
              A (5) (1 .. Len (5)),
              A (6) (1 .. Len (6)),
              N,
              Work,
              Out_V);
      else
         S :=
           Damp.Modal_Damping_Ratios
             (A (7) (1 .. Len (7)),
              A (4) (1 .. Len (4)),
              A (5) (1 .. Len (5)),
              N,
              Out_V);
      end if;
      if not S.Ok then
         return Fail (S.Failure);
      end if;
      Assert
        (Out_V (Out_V'Last) = 0.0 and Work (Work'Last) = 0.0, "matrix tails");
      if Name = "modal_damping_matrix" then
         declare
            Ratios : Damp.Vector (1 .. N);
         begin
            S :=
              Damp.Modal_Damping_Ratios
                (Out_V, A (4) (1 .. Len (4)), A (5) (1 .. Len (5)), N, Ratios);
            Assert (S.Ok, "matrix ratio roundtrip");
            for J in 1 .. N loop
               Assert
                 (abs (Ratios (J) - A (6) (J)) < 64.0 * Epsilon,
                  "modal damping");
               for I in 1 .. N loop
                  Assert
                    (Out_V ((I - 1) * N + J) = Out_V ((J - 1) * N + I),
                     "symmetric damping matrix");
               end loop;
            end loop;
         end;
      end if;
      return Make (Values (Out_V));
   end Matrix_Evaluate;

   function Kind_Text (E : Error) return String
   is (case E.Kind is
         when Invalid_Input         =>
           "InvalidInput:" & Names.To_String (E.Name),
         when Unstable              => "Unstable",
         when Not_Positive_Definite => "NotPositiveDefinite",
         when Not_Converged         => "NotConverged");

   procedure Check_Row (R : Row; O_Actual : Outcome) is
   begin
      declare
         O        : constant Outcome := O_Actual;
         Expected : constant String := To_String (R (7));
         Index    : constant Natural := Natural'Value (To_String (R (6)));
      begin
         Assert (O.Ok = (Expected = "-"), To_String (R (1)) & " result kind");
         if not O.Ok then
            Assert
              (Kind_Text (O.Failure) = Expected, To_String (R (1)) & " error");
         else
            declare
               Y  : constant Long_Float := Long_Float (O.Items (Index + 1));
               Ov : constant Long_Float := Number (To_String (R (8)));
               Sc : constant Long_Float := Number (To_String (R (9)));
               Kk : constant Long_Float := Number (To_String (R (10)));
            begin
               Assert
                 (Fixture_Replay.Route_O (Y, Ov, Sc, Kk, Long_Float (Epsilon)),
                  To_String (R (1)) & " " & To_String (R (3)) & " O");
               if To_String (R (11)) /= "-" then
                  Assert
                    (Fixture_Replay.Route_X
                       (Y,
                        Number (To_String (R (11))),
                        Ov,
                        Sc,
                        Kk,
                        Long_Float (Epsilon)),
                     To_String (R (1)) & " " & To_String (R (3)) & " X");
               end if;
            end;
         end if;
      end;
   end Check_Row;

   --  Given every fixture row of the three modules, when replayed, then
   --  values pass routes O and X, and error rows match kind and name.
   procedure Replay is
      Path   : constant String :=
        (if Real'Machine_Mantissa = 24 then "cases_f32.tsv" else "cases.tsv");
      Data   : constant Table := Read ("../tests/fixtures/" & Path);
      type Names_T is
        (Rayleigh_Coefficients,
         Rayleigh_Ratio,
         Zeta_From_Decay,
         Zeta_From_Half_Power,
         Harmonic_Response,
         Resonance_Peak,
         Modes);
      Counts : array (Names_T) of Natural := [others => 0];
   begin
      for R of Data.Rows loop
         declare
            Fn : constant String := To_String (R (1));
         begin
            for F in Names_T loop
               if Fn = To_Lower (Names_T'Image (F)) then
                  Counts (F) := Counts (F) + 1;
                  Check_Row (R, Evaluate (R));
               end if;
            end loop;
         end;
      end loop;
      Assert
        (Counts (Rayleigh_Coefficients) = 14
         and Counts (Rayleigh_Ratio) = 4
         and Counts (Zeta_From_Decay) = 8
         and Counts (Zeta_From_Half_Power) = 7
         and Counts (Harmonic_Response) = 279
         and Counts (Resonance_Peak) = 15
         and Counts (Modes) = 66,
         "row counts");
   end Replay;

   --  Given all matrix fixture rows, when replayed, then O and X bounds hold.
   procedure Matrix_Replay is
      Path  : constant String :=
        (if Real'Machine_Mantissa = 24
         then "damping_matrix_f32.tsv"
         else "damping_matrix.tsv");
      Data  : constant Table := Read ("../tests/data/" & Path);
      Count : Natural := 0;
   begin
      for R of Data.Rows loop
         Check_Row (R, Matrix_Evaluate (R));
         Count := Count + 1;
      end loop;
      Assert (Count = 13, "matrix fixture count");
   end Matrix_Replay;

   --  Given a Rayleigh pair, when the ratio is read back, then it matches.
   procedure Rayleigh_Roundtrip is
      Wi : constant Real := Tau;
      Wj : constant Real := 3.0 * Tau;
      P  : constant Damp.Pair_Result :=
        Damp.Rayleigh_Coefficients (Wi, Wj, 0.05, 0.03);
      Z  : constant Damp.Real_Result :=
        Damp.Rayleigh_Ratio (P.Value (1), P.Value (2), Wi);
   begin
      Assert (P.Ok and Z.Ok, "ok");
      Assert (abs (Z.Value - 0.05) < 64.0 * Epsilon, "ratio at wi");
   end Rayleigh_Roundtrip;

   --  Given bad inputs, when checked, then the first bad name in Rust order.
   procedure Input_Errors is
      Bad : constant Values := [NaN, Inf, -Inf, 0.0, -1.0];
   begin
      for B of Bad loop
         Assert
           (Names.To_String
              (Damp.Rayleigh_Coefficients (B, 2.0, 0.1, 0.1).Failure.Name)
            = "omega_i",
            "omega_i");
         Assert
           (Names.To_String
              (Damp.Rayleigh_Coefficients (1.0, B, 0.1, 0.1).Failure.Name)
            = "omega_j",
            "omega_j");
         Assert
           (Names.To_String (Damp.Rayleigh_Ratio (0.1, 0.1, B).Failure.Name)
            = "omega",
            "omega");
         Assert
           (Names.To_String (Damp.Zeta_From_Decay (B, 0.5, 1).Failure.Name)
            = "u_first",
            "u_first");
         Assert
           (Names.To_String (Damp.Zeta_From_Decay (1.0, B, 1).Failure.Name)
            = "u_last",
            "u_last");
         Assert
           (Names.To_String (Damp.Zeta_From_Half_Power (B, 2.0).Failure.Name)
            = "f1",
            "f1");
         Assert
           (Names.To_String (Damp.Zeta_From_Half_Power (1.0, B).Failure.Name)
            = "f2",
            "f2");
      end loop;
      for B of Values'[NaN, Inf, -Inf, -1.0] loop
         Assert
           (Names.To_String
              (Damp.Rayleigh_Coefficients (1.0, 2.0, B, 0.1).Failure.Name)
            = "zeta_i",
            "zeta_i");
         Assert
           (Names.To_String
              (Damp.Rayleigh_Coefficients (1.0, 2.0, 0.1, B).Failure.Name)
            = "zeta_j",
            "zeta_j");
         Assert
           (Names.To_String (Harm.Harmonic_Response (B, B).Failure.Name)
            = "zeta",
            "harmonic zeta first");
         Assert
           (Names.To_String (Harm.Harmonic_Response (0.1, B).Failure.Name)
            = "r",
            "harmonic r");
      end loop;
      for B of Values'[NaN, Inf, -Inf] loop
         Assert
           (Names.To_String (Damp.Rayleigh_Ratio (B, 0.1, 1.0).Failure.Name)
            = "a0",
            "a0 finite");
         Assert
           (Names.To_String (Damp.Rayleigh_Ratio (0.1, B, 1.0).Failure.Name)
            = "a1",
            "a1 finite");
      end loop;
      Assert
        (Names.To_String
           (Damp.Rayleigh_Coefficients (1.0, 1.0, NaN, 0.1).Failure.Name)
         = "omega_j",
         "equal frequencies first");
   end Input_Errors;

   procedure Input_Order is
      D : Damp.Real_Result;
   begin
      D := Damp.Zeta_From_Decay (1.0, 2.0, 0);
      Assert
        (not D.Ok and then Names.To_String (D.Failure.Name) = "u_last",
         "u_last first");
      D := Damp.Zeta_From_Decay (1.0, 0.5, 0);
      Assert
        (not D.Ok and then Names.To_String (D.Failure.Name) = "cycles",
         "cycles");
      D := Damp.Rayleigh_Ratio (NaN, NaN, 0.0);
      Assert (not D.Ok and then Names.To_String (D.Failure.Name) = "a0", "a0");
      Assert (Damp.Rayleigh_Ratio (-0.1, -0.1, 1.0).Ok, "negative a allowed");
      Assert (not Harm.Harmonic_Response (0.0, 1.0).Ok, "resonance");
      Assert
        (Harm.Resonance_Peak (2.0).Value (1) = 0.0
         and Harm.Resonance_Peak (2.0).Value (2) = 1.0,
         "peak limit");
   end Input_Order;

   --  Given a diagonal pair, when solved, then modes are sorted ascending.
   procedure Sorted_Modes is
      K    : constant Mod_P.Vector := [3.0, 0.0, 0.0, 1.0];
      M    : constant Mod_P.Vector := [1.0, 0.0, 0.0, 1.0];
      Om   : Mod_P.Vector (1 .. 2) := [others => 0.0];
      Phi  : Mod_P.Vector (1 .. 4) := [others => 0.0];
      Work : Mod_P.Vector (1 .. 12) := [others => 0.0];
      S    : constant Mod_P.Status := Mod_P.Modes (K, M, 2, Om, Phi, Work);
      Bad  : constant Mod_P.Vector := [-1.0, 0.0, 0.0, 1.0];
      T    : constant Mod_P.Status := Mod_P.Modes (K, Bad, 2, Om, Phi, Work);
   begin
      Assert (S.Ok and Om (1) = 1.0 and Om (2) = 3.0, "sorted");
      Assert
        (not T.Ok
         and then T.Failure.Kind = Not_Positive_Definite
         and then T.Failure.Column = 0,
         "not pd");
   end Sorted_Modes;
   --  Given valid decay and half-power data, when estimated, then recover zeta.
   procedure Damping_Properties is
      Sys    : constant Sdof := (3.0, 0.05);
      Period : constant Real :=
        Tau / (Sys.Omega * Math.Sqrt (1.0 - Sys.Zeta * Sys.Zeta));
      Last   : Motion.State_Result;
      Z      : Damp.Real_Result;
      Center : constant Real := 1.0 - 2.0 * 0.1 * 0.1;
      Width  : constant Real := 2.0 * 0.1 * Math.Sqrt (1.0 - 0.1 * 0.1);
      P      : Damp.Pair_Result;
   begin
      for Cycles in 1 .. 3 loop
         Last := Motion.Free_Response (Sys, 1.0, 0.0, Period * Real (Cycles));
         Z := Damp.Zeta_From_Decay (1.0, Last.Value (1), Cycles);
         Assert
           (Z.Ok and then abs (Z.Value - Sys.Zeta) < 64.0 * Epsilon, "decay");
      end loop;
      Assert (Damp.Zeta_From_Decay (1.0, 1.0, 1).Value = 0.0, "no decay");
      for Scale of Values'[1.0, 17.0] loop
         Z :=
           Damp.Zeta_From_Half_Power
             (Scale * Math.Sqrt (Center - Width),
              Scale * Math.Sqrt (Center + Width));
         Assert
           (Z.Ok and then abs (Z.Value - 0.1) < 64.0 * Epsilon, "half power");
      end loop;
      for Reverse_Order in Boolean loop
         P :=
           (if Reverse_Order
            then Damp.Rayleigh_Coefficients (3.0 * Tau, Tau, 0.03, 0.05)
            else Damp.Rayleigh_Coefficients (Tau, 3.0 * Tau, 0.05, 0.03));
         Assert
           (abs (Damp.Rayleigh_Ratio (P.Value (1), P.Value (2), Tau).Value
                 - 0.05)
            < 64.0 * Epsilon,
            "first mode");
         Assert
           (abs (Damp.Rayleigh_Ratio (P.Value (1), P.Value (2), 3.0 * Tau)
                   .Value
                 - 0.03)
            < 64.0 * Epsilon,
            "second mode");
      end loop;
      P := Damp.Rayleigh_Coefficients (Tau, 3.0 * Tau, 0.0, 0.0);
      Assert (P.Value = Damp.Pair'[0.0, 0.0], "zero coefficients");
   end Damping_Properties;

   --  Given harmonic ratios, when evaluated, then static and peak identities hold.
   procedure Harmonic_Properties is
      X       : Harm.Response_Result;
      Peak    : constant Harm.Peak_Result := Harm.Resonance_Peak (0.05);
      R       : constant Real := Peak.Value (1);
      At_Peak : constant Real := Harm.Harmonic_Response (0.05, R).Value (1);
   begin
      for Zeta of Values'[0.0, 0.05, 0.3, 1.0, 2.0, 50.0] loop
         X := Harm.Harmonic_Response (Zeta, 0.0);
         Assert
           (X.Ok and then X.Value (1) = 1.0 and then X.Value (2) = 0.0,
            "static force");
         X := Harm.Harmonic_Response (Zeta, Math.Sqrt (2.0));
         Assert
           (X.Ok and then abs (X.Value (5) - 1.0) < 64.0 * Epsilon,
            "transmissibility");
      end loop;
      X := Harm.Harmonic_Response (0.05, 1.0E6);
      Assert
        (X.Ok and then abs (X.Value (4) - 1.0) < Max (1.0E-9, 64.0 * Epsilon),
         "large ratio");
      Assert
        (At_Peak > Harm.Harmonic_Response (0.05, R * 1.001).Value (1),
         "right peak");
      Assert
        (At_Peak > Harm.Harmonic_Response (0.05, R * 0.999).Value (1),
         "left peak");
      Assert (not Harm.Resonance_Peak (0.0).Ok, "undamped peak");
   end Harmonic_Properties;

   --  Given invalid matrix inputs, when checked, then buffers keep their values.
   procedure Matrix_Errors is
      Unit        : constant Damp.Vector := [1.0];
      Empty       : constant Damp.Vector (1 .. 0) := [others => 0.0];
      Out_V, Work : Damp.Vector (1 .. 1) := [123.0];
      S           : Damp.Status;
      procedure Named (Expected : String) is
      begin
         Assert
           (not S.Ok
            and then S.Failure.Kind = Invalid_Input
            and then Names.To_String (S.Failure.Name) = Expected,
            Expected);
         Assert (Out_V (1) = 123.0 and Work (1) = 123.0, "unchanged buffers");
      end Named;
   begin
      S := Damp.Rayleigh_Damping_Matrix (NaN, NaN, Empty, Empty, 1, Out_V);
      Named ("a0");
      S := Damp.Rayleigh_Damping_Matrix (0.0, Inf, Empty, Empty, 1, Out_V);
      Named ("a1");
      S := Damp.Rayleigh_Damping_Matrix (0.0, 0.0, Empty, Empty, 1, Out_V);
      Named ("m");
      S := Damp.Rayleigh_Damping_Matrix (0.0, 0.0, Unit, Empty, 1, Out_V);
      Named ("k");
      S :=
        Damp.Rayleigh_Damping_Matrix (0.0, 0.0, Unit, Unit, 1, Out_V (1 .. 0));
      Named ("c");
      for Bad of Values'[NaN, Inf, -Inf, -1.0, 0.0] loop
         S :=
           Damp.Modal_Damping_Matrix
             (Unit, Unit, [Bad], [NaN], 1, Work, Out_V);
         Named ("omega2");
         S := Damp.Modal_Damping_Ratios (Unit, Unit, [Bad], 1, Out_V);
         Named ("omega2");
      end loop;
      for Bad of Values'[NaN, Inf, -Inf, -1.0] loop
         S :=
           Damp.Modal_Damping_Matrix (Unit, Unit, Unit, [Bad], 1, Work, Out_V);
         Named ("zeta");
      end loop;
      for Bad of Values'[NaN, Inf, -Inf] loop
         S :=
           Damp.Modal_Damping_Matrix
             ([Bad], [Bad], Unit, Unit, 1, Work, Out_V);
         Named ("m");
         S :=
           Damp.Modal_Damping_Matrix (Unit, [Bad], Unit, Unit, 1, Work, Out_V);
         Named ("phi");
         S := Damp.Modal_Damping_Ratios ([Bad], [Bad], Unit, 1, Out_V);
         Named ("c");
         S := Damp.Modal_Damping_Ratios (Unit, [Bad], Unit, 1, Out_V);
         Named ("phi");
      end loop;
      S :=
        Damp.Modal_Damping_Matrix
          (Unit, Unit, Unit, Unit, 1, Work (1 .. 0), Out_V);
      Named ("work");
      S :=
        Damp.Modal_Damping_Matrix
          (Unit, Unit, Unit, Unit, 1, Work, Out_V (1 .. 0));
      Named ("c");
      S := Damp.Modal_Damping_Ratios (Unit, Unit, Unit, 1, Out_V (1 .. 0));
      Named ("zeta");
   end Matrix_Errors;

   --  Given invalid orders, when called, then return n errors without exceptions.
   procedure Matrix_Order_Errors is
      Empty       : constant Damp.Vector (1 .. 0) := [others => 0.0];
      Work, Out_V : Damp.Vector (1 .. 0);
      S           : Damp.Status;
   begin
      for Large in Boolean loop
         declare
            N : constant Natural := (if Large then Natural'Last else 0);
         begin
            S :=
              Damp.Rayleigh_Damping_Matrix (NaN, NaN, Empty, Empty, N, Out_V);
            Assert
              (not S.Ok and then Names.To_String (S.Failure.Name) = "n",
               "matrix n");
            S :=
              Damp.Modal_Damping_Matrix
                (Empty, Empty, Empty, Empty, N, Work, Out_V);
            Assert
              (not S.Ok and then Names.To_String (S.Failure.Name) = "n",
               "modal n");
            S := Damp.Modal_Damping_Ratios (Empty, Empty, Empty, N, Out_V);
            Assert
              (not S.Ok and then Names.To_String (S.Failure.Name) = "n",
               "ratios n");
         end;
      end loop;
   end Matrix_Order_Errors;

   --  Given equal diagonal modes, when sorted, then the initial order is kept.
   procedure Equal_Modes is
      K    : constant Mod_P.Vector :=
        [12.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 6.0];
      M    : constant Mod_P.Vector :=
        [2.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 3.0];
      Om   : Mod_P.Vector (1 .. 3);
      Phi  : Mod_P.Vector (1 .. 9);
      Work : Mod_P.Vector (1 .. 27);
      S    : constant Mod_P.Status := Mod_P.Modes (K, M, 3, Om, Phi, Work);
   begin
      Assert (S.Ok and then Mod_P.Modes_Work_Len (3) = 27, "work length");
      Assert
        (abs (Om (1) - 2.0) < 64.0 * Epsilon
         and abs (Om (2) - 2.0) < 64.0 * Epsilon
         and abs (Om (3) - 6.0) < 64.0 * Epsilon,
         "equal values");
      Assert
        (Phi (2) > 0.0 and Phi (6) > 0.0 and Phi (7) > 0.0, "stable order");
      Identities (K, M, Om, Phi, 3);
   end Equal_Modes;

   --  Given invalid buffers, when checked, then argument order and tails hold.
   procedure Modes_Errors is
      Empty : constant Mod_P.Vector (1 .. 0) := [others => 0.0];
      Unit  : constant Mod_P.Vector := [1.0];
      Om    : Mod_P.Vector (1 .. 2) := [0.0, 17.0];
      Phi   : Mod_P.Vector (1 .. 2) := [0.0, 19.0];
      Work  : Mod_P.Vector (1 .. 12) := [others => 0.0];
      S     : Mod_P.Status;
      procedure Named (Expected : String) is
      begin
         Assert
           (not S.Ok
            and then S.Failure.Kind = Invalid_Input
            and then Names.To_String (S.Failure.Name) = Expected,
            Expected);
      end Named;
   begin
      S := Mod_P.Modes (Empty, Empty, 0, Om, Phi, Work);
      Named ("n");
      S := Mod_P.Modes (Empty, Empty, Natural'Last, Om, Phi, Work);
      Named ("n");
      S := Mod_P.Modes (Empty, Empty, 1, Om, Phi, Work);
      Named ("k");
      S := Mod_P.Modes ([NaN], Empty, 1, Om, Phi, Work);
      Named ("k");
      S := Mod_P.Modes (Unit, Empty, 1, Om, Phi, Work);
      Named ("m");
      S := Mod_P.Modes (Unit, [Inf], 1, Om, Phi, Work);
      Named ("m");
      S := Mod_P.Modes (Unit, Unit, 1, Om (1 .. 0), Phi, Work);
      Named ("omega2");
      S := Mod_P.Modes (Unit, Unit, 1, Om, Phi (1 .. 0), Work);
      Named ("phi");
      S := Mod_P.Modes (Unit, Unit, 1, Om, Phi, Work (1 .. 2));
      Named ("work");
      S := Mod_P.Modes ([8.0], [2.0], 1, Om, Phi, Work);
      Assert
        (S.Ok and then abs (Om (1) - 4.0) < 64.0 * Epsilon, "scalar mode");
      Assert
        (abs (2.0 * Phi (1) * Phi (1) - 1.0) < 64.0 * Epsilon
         and Phi (1) > 0.0,
         "scalar normalization");
      Assert
        (Om (2) = 17.0 and Phi (2) = 19.0 and Work (4) = 0.0, "output tails");
      declare
         O : Mod_P.Vector (1 .. 2);
         P : Mod_P.Vector (1 .. 4);
      begin
         S :=
           Mod_P.Modes
             ([1.0, 0.0, 0.0, 1.0], [1.0, 2.0, 2.0, 1.0], 2, O, P, Work);
         Assert
           (not S.Ok
            and then S.Failure.Kind = Not_Positive_Definite
            and then S.Failure.Column = 1,
            "second pivot");
      end;
   end Modes_Errors;

   --  Given large finite damping, when q overflows, then rescale or return r.
   procedure Harmonic_Overflow is
      X : Harm.Response_Result;
   begin
      X := Harm.Harmonic_Response (Max_Value * 0.75, 0.5);
      Assert
        (X.Ok and then X.Value (1) > 0.0 and then X.Value (1) < Min_Positive,
         "rescued damping product");
      Assert (X.Value (5) = 1.0, "subnormal ratio");
      X := Harm.Harmonic_Response (Max_Value, 0.9);
      Assert
        (not X.Ok
         and then X.Failure.Kind = Invalid_Input
         and then Names.To_String (X.Failure.Name) = "r",
         "unrepresentable response");
   end Harmonic_Overflow;

begin
   Matrix_Order_Errors;
   Matrix_Errors;
   Replay;
   Matrix_Replay;
   Damping_Properties;
   Harmonic_Properties;
   Harmonic_Overflow;
   Rayleigh_Roundtrip;
   Input_Errors;
   Input_Order;
   Sorted_Modes;
   Equal_Modes;
   Modes_Errors;
end Modal_Tests;
