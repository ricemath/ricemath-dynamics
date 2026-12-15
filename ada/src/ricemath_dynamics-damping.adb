pragma Ada_2022;

with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Dynamics.Damping
  with SPARK_Mode => Off  --  float arithmetic and math functions
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   type Rule is (Finite, Positive_Rule, Nonnegative);

   function Fails (V : Real; R : Rule) return Boolean
   is (not Is_Finite (V)
       or else (R = Positive_Rule and then not (V > Zero))
       or else (R = Nonnegative and then V < Zero));

   function Check (Name : String; V : Real; R : Rule) return Status is
   begin
      if not Fails (V, R) then
         return (Ok => True);
      end if;
      return
        (Ok      => False,
         Failure =>
           Invalid
             (Name,
              (case R is
                 when Finite        => "must be finite",
                 when Positive_Rule => "must be finite and greater than 0",
                 when Nonnegative   => "must be finite and not negative")));
   end Check;

   function Hypot (X, Y : Real) return Real is
      A : constant Real := Max (abs X, abs Y);
      B : constant Real := Min (abs X, abs Y);
      R : Real;
   begin
      if not Is_Finite (A) or else A = Zero then
         return A;
      end if;
      R := B / A;
      return A * Math.Sqrt (One + R * R);
   end Hypot;

   function Fail_Pair (E : Error) return Pair_Result
   is (Ok => False, Failure => E);

   function Fail_Real (E : Error) return Real_Result
   is (Ok => False, Failure => E);

   type Checks is array (Positive range <>) of Status;
   function First_Error (Steps : Checks) return Status is
   begin
      for S of Steps loop
         if not S.Ok then
            return S;
         end if;
      end loop;
      return (Ok => True);
   end First_Error;

   function Rayleigh_Coefficients
     (Omega_I, Omega_J, Zeta_I, Zeta_J : Real) return Pair_Result
   is
      Checks    : constant array (1 .. 4) of Status :=
        [Check ("omega_i", Omega_I, Positive_Rule),
         Check ("omega_j", Omega_J, Positive_Rule),
         Check ("zeta_i", Zeta_I, Nonnegative),
         Check ("zeta_j", Zeta_J, Nonnegative)];
      D, A0, A1 : Real;
   begin
      for I in 1 .. 2 loop
         if not Checks (I).Ok then
            return Fail_Pair (Checks (I).Failure);
         end if;
      end loop;
      if Omega_J = Omega_I then
         return Fail_Pair (Invalid ("omega_j", "must differ from omega_i"));
      end if;
      for I in 3 .. 4 loop
         if not Checks (I).Ok then
            return Fail_Pair (Checks (I).Failure);
         end if;
      end loop;
      D := (Omega_J - Omega_I) * (Omega_J + Omega_I);
      A0 :=
        Two * Omega_I * Omega_J * (Zeta_I * Omega_J - Zeta_J * Omega_I) / D;
      A1 := Two * (Zeta_J * Omega_J - Zeta_I * Omega_I) / D;
      return (Ok => True, Value => [A0, A1]);
   end Rayleigh_Coefficients;

   function Rayleigh_Ratio (A0, A1, Omega : Real) return Real_Result is
      S : constant Status :=
        First_Error
          ([Check ("a0", A0, Finite),
            Check ("a1", A1, Finite),
            Check ("omega", Omega, Positive_Rule)]);
   begin
      return
        (if not S.Ok
         then Fail_Real (S.Failure)
         else (Ok => True, Value => A0 / (Two * Omega) + A1 * Omega / Two));
   end Rayleigh_Ratio;

   function Zeta_From_Decay
     (U_First, U_Last : Real; Cycles : Natural) return Real_Result
   is
      S     : constant Status :=
        First_Error
          ([Check ("u_first", U_First, Positive_Rule),
            Check ("u_last", U_Last, Positive_Rule)]);
      Decay : Real;
   begin
      if not S.Ok then
         return Fail_Real (S.Failure);
      elsif U_Last > U_First then
         return Fail_Real (Invalid ("u_last", "must not exceed u_first"));
      elsif Cycles = 0 then
         return Fail_Real (Invalid ("cycles", "must be at least 1"));
      end if;
      Decay := Math.Log (U_First / U_Last) / Real (Cycles);
      return (Ok => True, Value => Decay / Hypot (Tau, Decay));
   end Zeta_From_Decay;

   function Zeta_From_Half_Power (F1, F2 : Real) return Real_Result is
      S   : constant Status :=
        First_Error
          ([Check ("f1", F1, Positive_Rule), Check ("f2", F2, Positive_Rule)]);
      Num : constant Real := (F2 - F1) * (F2 + F1);
      Den : constant Real := F1 * F1 + F2 * F2;
   begin
      if not S.Ok then
         return Fail_Real (S.Failure);
      elsif F2 <= F1 then
         return Fail_Real (Invalid ("f2", "must exceed f1"));
      end if;
      return (Ok => True, Value => Math.Sin (Math.Arctan (Num, Den) / Two));
   end Zeta_From_Half_Power;

   --  The order must be positive and n*n must fit.
   function Order_Ok (N : Natural) return Boolean
   is (N > 0 and then N <= Natural'Last / N);

   function Bad_Order return Status
   is (Ok => False, Failure => Invalid ("n", "invalid order"));

   function Buffer (A : Vector; Size : Natural; Name : String) return Status
   is (if A'Length >= Size
       then (Ok => True)
       else (Ok => False, Failure => Invalid (Name, "slice is too short")));

   function Input
     (A : Vector; Size : Natural; Name : String; R : Rule) return Status
   is
      S : constant Status := Buffer (A, Size, Name);
   begin
      if not S.Ok then
         return S;
      end if;
      for I in A'First .. A'First + Size - 1 loop
         if Fails (A (I), R) then
            return Check (Name, A (I), R);
         end if;
      end loop;
      return (Ok => True);
   end Input;

   function Cell (A : Vector; N, I, J : Natural) return Real
   is (A (A'First + I * N + J));

   function Rayleigh_Damping_Matrix
     (A0, A1 : Real; M, K : Vector; N : Natural; C : in out Vector)
      return Status
   is
      Size : Natural;
      S    : Status;
   begin
      if not Order_Ok (N) then
         return Bad_Order;
      end if;
      Size := N * N;
      S :=
        First_Error
          ([Check ("a0", A0, Finite),
            Check ("a1", A1, Finite),
            Input (M, Size, "m", Finite),
            Input (K, Size, "k", Finite),
            Buffer (C, Size, "c")]);
      if not S.Ok then
         return S;
      end if;
      for I in 0 .. Size - 1 loop
         C (C'First + I) := A0 * M (M'First + I) + A1 * K (K'First + I);
      end loop;
      return (Ok => True);
   end Rayleigh_Damping_Matrix;

   function Modal_Damping_Matrix
     (M, Phi, Omega2, Zeta : Vector;
      N                    : Natural;
      Work                 : in out Vector;
      C                    : in out Vector) return Status
   is
      Size : Natural;
      S    : Status;
      Sum  : Real;
   begin
      if not Order_Ok (N) then
         return Bad_Order;
      end if;
      Size := N * N;
      S :=
        First_Error
          ([Input (M, Size, "m", Finite),
            Input (Phi, Size, "phi", Finite),
            Input (Omega2, N, "omega2", Positive_Rule),
            Input (Zeta, N, "zeta", Nonnegative),
            Buffer (Work, Size, "work"),
            Buffer (C, Size, "c")]);
      if not S.Ok then
         return S;
      end if;
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            Sum := Zero;
            for R in 0 .. N - 1 loop
               Sum := Sum + Cell (M, N, I, R) * Cell (Phi, N, J, R);
            end loop;
            Work (Work'First + I * N + J) := Sum;
         end loop;
      end loop;
      for I in 0 .. N - 1 loop
         for L in 0 .. N - 1 loop
            Sum := Zero;
            for J in 0 .. N - 1 loop
               Sum :=
                 Sum
                 + Cell (Work, N, I, J)
                   * (Two
                      * Zeta (Zeta'First + J)
                      * Math.Sqrt (Omega2 (Omega2'First + J)))
                   * Cell (Work, N, L, J);
            end loop;
            C (C'First + I * N + L) := Sum;
         end loop;
      end loop;
      for I in 0 .. N - 1 loop
         for L in I + 1 .. N - 1 loop
            Sum := (Cell (C, N, I, L) + Cell (C, N, L, I)) / Two;
            C (C'First + I * N + L) := Sum;
            C (C'First + L * N + I) := Sum;
         end loop;
      end loop;
      return (Ok => True);
   end Modal_Damping_Matrix;

   function Modal_Damping_Ratios
     (C, Phi, Omega2 : Vector; N : Natural; Zeta : in out Vector) return Status
   is
      Size    : Natural;
      Steps   : array (1 .. 4) of Status;
      Sum, Cp : Real;
   begin
      if not Order_Ok (N) then
         return Bad_Order;
      end if;
      Size := N * N;
      S :=
        First_Error
          ([Input (C, Size, "c", Finite),
            Input (Phi, Size, "phi", Finite),
            Input (Omega2, N, "omega2", Positive_Rule),
            Buffer (Zeta, N, "zeta")]);
      if not S.Ok then
         return S;
      end if;
      for J in 0 .. N - 1 loop
         Sum := Zero;
         for I in 0 .. N - 1 loop
            Cp := Zero;
            for L in 0 .. N - 1 loop
               Cp := Cp + Cell (C, N, I, L) * Cell (Phi, N, J, L);
            end loop;
            Sum := Sum + Cell (Phi, N, J, I) * Cp;
         end loop;
         Zeta (Zeta'First + J) :=
           Sum / (Two * Math.Sqrt (Omega2 (Omega2'First + J)));
      end loop;
      return (Ok => True);
   end Modal_Damping_Ratios;
end Ricemath_Dynamics.Damping;
