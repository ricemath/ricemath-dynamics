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
   package D is new Core.Damping;
   package H is new Core.Harmonic;
   package E is new Core.Modes;
   use Core;
   use type D.Pair;
   use type H.Peak;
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
            Items : Values (1 .. 64);

         when False =>
            Failure : Error;
      end case;
   end record;
   function Fail (E : Error) return Outcome
   is (Ok => False, Failure => E);
   function Make (V : Values) return Outcome
   is (Ok => True, Items => V & Values'(V'Length + 1 .. 64 => 0.0));

   procedure Close (Actual, Expected : Real; Label_Text : String) is
   begin
      Assert (abs (Actual - Expected) < 64.0 * Epsilon, Label_Text);
   end Close;

   procedure Named (E : Error; Name : String) is
   begin
      Assert
        (E.Kind = Invalid_Input and then Names.To_String (E.Name) = Name,
         Name);
   end Named;

   --  Given solved modes, when projected, then M and K are diagonal.
   procedure Identities (K, M, Om, Phi : E.Vector; N : Natural) is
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
      N     : constant Natural := Natural (A (1));
      NN    : constant Natural := N * N;
      Short : constant Boolean := To_String (R (3)) = "short_work";
      K     : constant Values :=
        (if A'Length >= 1 + NN then A (2 .. 1 + NN) else A (1 .. 0));
      M     : constant Values :=
        (if A'Length >= 1 + 2 * NN
         then A (2 + NN .. 1 + 2 * NN)
         else A (1 .. 0));
      Om    : E.Vector (1 .. N) := [others => 0.0];
      Phi   : E.Vector (1 .. NN) := [others => 0.0];
      Work  : E.Vector (1 .. 3 * NN - Boolean'Pos (Short)) := [others => 0.0];
      S     : constant E.Status :=
        E.Modes (E.Vector (K), E.Vector (M), N, Om, Phi, Work);
      Out_V : Values (1 .. N + NN);
   begin
      if not S.Ok then
         return Fail (S.Failure);
      end if;
      if To_String (R (3)) = "shear3" then
         Identities (E.Vector (K), E.Vector (M), Om, Phi, N);
      end if;
      Out_V (1 .. N) := Values (Om);
      Out_V (N + 1 .. N + NN) := Values (Phi);
      return Make (Out_V);
   end Evaluate_Modes;

   function Wrap (X : D.Pair_Result) return Outcome
   is (if X.Ok then Make (Values (X.Value)) else Fail (X.Failure));
   function Wrap (X : D.Real_Result) return Outcome
   is (if X.Ok then Make ([X.Value]) else Fail (X.Failure));
   function Wrap (X : H.Response_Result) return Outcome
   is (if X.Ok then Make (Values (X.Value)) else Fail (X.Failure));
   function Wrap (X : H.Peak_Result) return Outcome
   is (if X.Ok then Make (Values (X.Value)) else Fail (X.Failure));

   function Evaluate (R : Row) return Outcome is
      Name : constant String := To_String (R (1));
      A    : constant Values := Split (To_String (R (4)));
   begin
      if Name = "rayleigh_coefficients" then
         return Wrap (D.Rayleigh_Coefficients (A (1), A (2), A (3), A (4)));
      elsif Name = "rayleigh_ratio" then
         return Wrap (D.Rayleigh_Ratio (A (1), A (2), A (3)));
      elsif Name = "zeta_from_decay" then
         return Wrap (D.Zeta_From_Decay (A (1), A (2), Natural (A (3))));
      elsif Name = "zeta_from_half_power" then
         return Wrap (D.Zeta_From_Half_Power (A (1), A (2)));
      elsif Name = "harmonic_response" then
         return Wrap (H.Harmonic_Response (A (1), A (2)));
      elsif Name = "resonance_peak" then
         return Wrap (H.Resonance_Peak (A (1)));
      end if;
      return Evaluate_Modes (R, A);
   end Evaluate;

   function Matrix_Evaluate (R : Row) return Outcome is
      Text        : constant String := To_String (R (4));
      type Blocks is array (1 .. 7) of D.Vector (1 .. 64);
      A           : Blocks := [others => [others => 0.0]];
      Len         : array (1 .. 7) of Natural := [others => 0];
      Start       : Positive := Text'First;
      Block       : Positive := 1;
      N           : constant Natural := Natural'Value (To_String (R (3)));
      Out_V, Work : D.Vector (1 .. N * N + 1) := [others => 0.0];
      S           : D.Status;
      Name        : constant String := To_String (R (1));
      function V (I : Positive) return D.Vector
      is (A (I) (1 .. Len (I)));
   begin
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = ';' then
            declare
               V : constant Values := Split (Text (Start .. I - 1));
            begin
               Len (Block) := V'Length;
               A (Block) (1 .. V'Length) := D.Vector (V);
            end;
            Start := I + 1;
            Block := Block + 1;
         end if;
      end loop;
      if Name = "rayleigh_damping_matrix" then
         S :=
           D.Rayleigh_Damping_Matrix
             (A (1) (1), A (1) (2), V (2), V (3), N, Out_V);
      elsif Name = "modal_damping_matrix" then
         S :=
           D.Modal_Damping_Matrix (V (2), V (4), V (5), V (6), N, Work, Out_V);
      else
         S := D.Modal_Damping_Ratios (V (7), V (4), V (5), N, Out_V);
      end if;
      if not S.Ok then
         return Fail (S.Failure);
      end if;
      Assert
        (Out_V (Out_V'Last) = 0.0 and Work (Work'Last) = 0.0, "matrix tails");
      if Name = "modal_damping_matrix" then
         declare
            Ratios : D.Vector (1 .. N);
         begin
            S := D.Modal_Damping_Ratios (Out_V, V (4), V (5), N, Ratios);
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

   procedure Check_Row (R : Row; O : Outcome) is
      Expected   : constant String := To_String (R (7));
      Index      : constant Natural := Natural'Value (To_String (R (6)));
      Label_Text : constant String :=
        To_String (R (1)) & " " & To_String (R (3));
      function Num (I : Positive) return Long_Float
      is (Number (To_String (R (I))));
   begin
      Assert (O.Ok = (Expected = "-"), Label_Text & " result kind");
      if not O.Ok then
         Assert (Kind_Text (O.Failure) = Expected, Label_Text & " error");
      else
         declare
            Y : constant Long_Float := Long_Float (O.Items (Index + 1));
         begin
            Assert
              (Fixture_Replay.Route_O
                 (Y, Num (8), Num (9), Num (10), Long_Float (Epsilon)),
               Label_Text & " O");
            if To_String (R (11)) /= "-" then
               Assert
                 (Fixture_Replay.Route_X
                    (Y,
                     Num (11),
                     Num (8),
                     Num (9),
                     Num (10),
                     Long_Float (Epsilon)),
                  Label_Text & " X");
            end if;
         end;
      end if;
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
      type Tally is array (Names_T) of Natural;
      Counts : Tally := [others => 0];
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
      Assert (Counts = Tally'[14, 4, 8, 7, 279, 15, 66], "row counts");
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

   --  Given bad inputs, when checked, then the first bad name in Rust order.
   procedure Input_Errors is
      Bad : constant Values := [NaN, Inf, -Inf, 0.0, -1.0];
   begin
      for B of Bad loop
         Named (D.Rayleigh_Coefficients (B, 2.0, 0.1, 0.1).Failure, "omega_i");
         Named (D.Rayleigh_Coefficients (1.0, B, 0.1, 0.1).Failure, "omega_j");
         Named (D.Rayleigh_Ratio (0.1, 0.1, B).Failure, "omega");
         Named (D.Zeta_From_Decay (B, 0.5, 1).Failure, "u_first");
         Named (D.Zeta_From_Decay (1.0, B, 1).Failure, "u_last");
         Named (D.Zeta_From_Half_Power (B, 2.0).Failure, "f1");
         Named (D.Zeta_From_Half_Power (1.0, B).Failure, "f2");
      end loop;
      for B of Values'[NaN, Inf, -Inf, -1.0] loop
         Named (D.Rayleigh_Coefficients (1.0, 2.0, B, 0.1).Failure, "zeta_i");
         Named (D.Rayleigh_Coefficients (1.0, 2.0, 0.1, B).Failure, "zeta_j");
         Named (H.Harmonic_Response (B, B).Failure, "zeta");
         Named (H.Harmonic_Response (0.1, B).Failure, "r");
      end loop;
      for B of Values'[NaN, Inf, -Inf] loop
         Named (D.Rayleigh_Ratio (B, 0.1, 1.0).Failure, "a0");
         Named (D.Rayleigh_Ratio (0.1, B, 1.0).Failure, "a1");
      end loop;
      Named (D.Rayleigh_Coefficients (1.0, 1.0, NaN, 0.1).Failure, "omega_j");
   end Input_Errors;

   procedure Input_Order is
   begin
      Named (D.Zeta_From_Decay (1.0, 2.0, 0).Failure, "u_last");
      Named (D.Zeta_From_Decay (1.0, 0.5, 0).Failure, "cycles");
      Named (D.Rayleigh_Ratio (NaN, NaN, 0.0).Failure, "a0");
      Assert (D.Rayleigh_Ratio (-0.1, -0.1, 1.0).Ok, "negative a allowed");
      Assert (not H.Harmonic_Response (0.0, 1.0).Ok, "resonance");
      Assert (H.Resonance_Peak (2.0).Value = H.Peak'[0.0, 1.0], "peak limit");
   end Input_Order;

   --  Given valid decay and half-power data, when estimated, then recover zeta.
   procedure Damping_Properties is
      Sys    : constant Sdof := (3.0, 0.05);
      Period : constant Real :=
        Tau / (Sys.Omega * Math.Sqrt (1.0 - Sys.Zeta * Sys.Zeta));
      Last   : Motion.State_Result;
      Z      : D.Real_Result;
      Center : constant Real := 1.0 - 2.0 * 0.1 * 0.1;
      Width  : constant Real := 2.0 * 0.1 * Math.Sqrt (1.0 - 0.1 * 0.1);
      P      : D.Pair_Result;
   begin
      for Cycles in 1 .. 3 loop
         Last := Motion.Free_Response (Sys, 1.0, 0.0, Period * Real (Cycles));
         Z := D.Zeta_From_Decay (1.0, Last.Value (1), Cycles);
         Close (Z.Value, Sys.Zeta, "decay");
      end loop;
      Assert (D.Zeta_From_Decay (1.0, 1.0, 1).Value = 0.0, "no decay");
      for Scale of Values'[1.0, 17.0] loop
         Z :=
           D.Zeta_From_Half_Power
             (Scale * Math.Sqrt (Center - Width),
              Scale * Math.Sqrt (Center + Width));
         Close (Z.Value, 0.1, "half power");
      end loop;
      for Reverse_Order in Boolean loop
         P :=
           (if Reverse_Order
            then D.Rayleigh_Coefficients (3.0 * Tau, Tau, 0.03, 0.05)
            else D.Rayleigh_Coefficients (Tau, 3.0 * Tau, 0.05, 0.03));
         Close
           (D.Rayleigh_Ratio (P.Value (1), P.Value (2), Tau).Value,
            0.05,
            "first mode");
         Close
           (D.Rayleigh_Ratio (P.Value (1), P.Value (2), 3.0 * Tau).Value,
            0.03,
            "second mode");
      end loop;
      P := D.Rayleigh_Coefficients (Tau, 3.0 * Tau, 0.0, 0.0);
      Assert (P.Value = D.Pair'[0.0, 0.0], "zero coefficients");
   end Damping_Properties;

   --  Given harmonic ratios, when evaluated, then static and peak identities hold.
   procedure Harmonic_Properties is
      X       : H.Response_Result;
      Peak    : constant H.Peak_Result := H.Resonance_Peak (0.05);
      R       : constant Real := Peak.Value (1);
      At_Peak : constant Real := H.Harmonic_Response (0.05, R).Value (1);
   begin
      for Zeta of Values'[0.0, 0.05, 0.3, 1.0, 2.0, 50.0] loop
         X := H.Harmonic_Response (Zeta, 0.0);
         Assert
           (X.Ok and then X.Value (1) = 1.0 and then X.Value (2) = 0.0,
            "static force");
         X := H.Harmonic_Response (Zeta, Math.Sqrt (2.0));
         Assert
           (X.Ok and then abs (X.Value (5) - 1.0) < 64.0 * Epsilon,
            "transmissibility");
      end loop;
      X := H.Harmonic_Response (0.05, 1.0E6);
      Assert
        (X.Ok and then abs (X.Value (4) - 1.0) < Max (1.0E-9, 64.0 * Epsilon),
         "large ratio");
      Assert
        (At_Peak > H.Harmonic_Response (0.05, R * 1.001).Value (1),
         "right peak");
      Assert
        (At_Peak > H.Harmonic_Response (0.05, R * 0.999).Value (1),
         "left peak");
      Assert (not H.Resonance_Peak (0.0).Ok, "undamped peak");
   end Harmonic_Properties;

   --  Given invalid matrix inputs, when checked, then names and buffers hold.
   procedure Matrix_Errors is
      type Field is (N_Field, A0, A1, M, K, Phi, Omega2, Zeta, Work_Field, C);
      type Operation is (Rayleigh, Modal, Ratios);
      Out_V, Work : D.Vector (1 .. 1) := [123.0];
      function Text (F : Field) return String
      is (case F is
            when N_Field    => "n",
            when Work_Field => "work",
            when others     => To_Lower (Field'Image (F)));
      procedure Check
        (Op : Operation; F : Field; Bad : Real := NaN; Order : Natural := 1)
      is
         S : D.Status;
         function V (Which : Field) return D.Vector
         is (if F = Which then [1 => Bad] else [1 => 1.0]);
         function Count (Which : Field) return Natural
         is (if F = Which then 0 else 1);
      begin
         case Op is
            when Rayleigh =>
               S :=
                 D.Rayleigh_Damping_Matrix
                   ((if F in N_Field | A0 then NaN else 0.0),
                    (if F in N_Field | A0 | A1 then NaN else 0.0),
                    V (M) (1 .. Count (M)),
                    V (K) (1 .. Count (K)),
                    Order,
                    Out_V (1 .. Count (C)));

            when Modal    =>
               S :=
                 D.Modal_Damping_Matrix
                   (V (M),
                    V (Phi),
                    V (Omega2),
                    V (Zeta),
                    Order,
                    Work (1 .. Count (Work_Field)),
                    Out_V (1 .. Count (C)));

            when Ratios   =>
               S :=
                 D.Modal_Damping_Ratios
                   (V (C),
                    V (Phi),
                    V (Omega2),
                    Order,
                    Out_V (1 .. Count (Zeta)));
         end case;
         Assert (not S.Ok, "matrix failure");
         Named (S.Failure, Text (F));
         Assert (Out_V (1) = 123.0 and Work (1) = 123.0, "unchanged buffers");
      end Check;
   begin
      for Op in Operation loop
         Check (Op, N_Field, Order => 0);
         Check (Op, N_Field, Order => Natural'Last);
      end loop;
      for F in A0 .. K loop
         Check (Rayleigh, F);
      end loop;
      Check (Rayleigh, C);
      for Bad of Values'[NaN, Inf, -Inf, -1.0, 0.0] loop
         Check (Modal, Omega2, Bad);
         Check (Ratios, Omega2, Bad);
      end loop;
      for Bad of Values'[NaN, Inf, -Inf, -1.0] loop
         Check (Modal, Zeta, Bad);
      end loop;
      for Bad of Values'[NaN, Inf, -Inf] loop
         Check (Modal, M, Bad);
         Check (Modal, Phi, Bad);
         Check (Ratios, C, Bad);
         Check (Ratios, Phi, Bad);
      end loop;
      Check (Modal, Work_Field);
      Check (Modal, C);
      Check (Ratios, Zeta);
   end Matrix_Errors;

   --  Given equal diagonal modes, when sorted, then the initial order is kept.
   procedure Equal_Modes is
      K    : constant E.Vector :=
        [12.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 6.0];
      M    : constant E.Vector :=
        [2.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 3.0];
      Om   : E.Vector (1 .. 3);
      Phi  : E.Vector (1 .. 9);
      Work : E.Vector (1 .. 27);
      S    : constant E.Status := E.Modes (K, M, 3, Om, Phi, Work);
   begin
      Assert (S.Ok and then E.Modes_Work_Len (3) = 27, "work length");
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
      Empty : constant E.Vector (1 .. 0) := [others => 0.0];
      Unit  : constant E.Vector := [1.0];
      Om    : E.Vector (1 .. 2) := [0.0, 17.0];
      Phi   : E.Vector (1 .. 2) := [0.0, 19.0];
      Work  : E.Vector (1 .. 12) := [others => 0.0];
      S     : E.Status;
      procedure Check (Expected : String) is
      begin
         Assert (not S.Ok, Expected);
         Named (S.Failure, Expected);
      end Check;
   begin
      S := E.Modes (Empty, Empty, 0, Om, Phi, Work);
      Check ("n");
      S := E.Modes (Empty, Empty, Natural'Last, Om, Phi, Work);
      Check ("n");
      S := E.Modes (Empty, Empty, 1, Om, Phi, Work);
      Check ("k");
      S := E.Modes ([NaN], Empty, 1, Om, Phi, Work);
      Check ("k");
      S := E.Modes (Unit, Empty, 1, Om, Phi, Work);
      Check ("m");
      S := E.Modes (Unit, [Inf], 1, Om, Phi, Work);
      Check ("m");
      S := E.Modes (Unit, Unit, 1, Om (1 .. 0), Phi, Work);
      Check ("omega2");
      S := E.Modes (Unit, Unit, 1, Om, Phi (1 .. 0), Work);
      Check ("phi");
      S := E.Modes (Unit, Unit, 1, Om, Phi, Work (1 .. 2));
      Check ("work");
      S := E.Modes ([8.0], [2.0], 1, Om, Phi, Work);
      Assert
        (S.Ok and then abs (Om (1) - 4.0) < 64.0 * Epsilon, "scalar mode");
      Assert
        (abs (2.0 * Phi (1) * Phi (1) - 1.0) < 64.0 * Epsilon
         and Phi (1) > 0.0,
         "scalar normalization");
      Assert
        (Om (2) = 17.0 and Phi (2) = 19.0 and Work (4) = 0.0, "output tails");
      declare
         O : E.Vector (1 .. 2);
         P : E.Vector (1 .. 4);
      begin
         S :=
           E.Modes
             ([1.0, 0.0, 0.0, 1.0], [-1.0, 0.0, 0.0, 1.0], 2, O, P, Work);
         Assert
           (not S.Ok
            and then S.Failure.Kind = Not_Positive_Definite
            and then S.Failure.Column = 0,
            "first pivot");
         S :=
           E.Modes ([1.0, 0.0, 0.0, 1.0], [1.0, 2.0, 2.0, 1.0], 2, O, P, Work);
         Assert
           (not S.Ok
            and then S.Failure.Kind = Not_Positive_Definite
            and then S.Failure.Column = 1,
            "second pivot");
      end;
   end Modes_Errors;

   --  Given large finite damping, when q overflows, then rescale or return r.
   procedure Harmonic_Overflow is
      X : H.Response_Result;
   begin
      X := H.Harmonic_Response (Max_Value * 0.75, 0.5);
      Assert
        (X.Ok and then X.Value (1) > 0.0 and then X.Value (1) < Min_Positive,
         "rescued damping product");
      Assert (X.Value (5) = 1.0, "subnormal ratio");
      X := H.Harmonic_Response (Max_Value, 0.9);
      Assert
        (not X.Ok
         and then X.Failure.Kind = Invalid_Input
         and then Names.To_String (X.Failure.Name) = "r",
         "unrepresentable response");
   end Harmonic_Overflow;

begin
   Matrix_Errors;
   Replay;
   Matrix_Replay;
   Damping_Properties;
   Harmonic_Properties;
   Harmonic_Overflow;
   Input_Errors;
   Input_Order;
   Equal_Modes;
   Modes_Errors;
end Modal_Tests;
