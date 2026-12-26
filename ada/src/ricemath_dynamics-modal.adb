with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Dynamics.Piecewise;

package body Ricemath_Dynamics.Modal
  with SPARK_Mode => Off  --  float arithmetic and math functions
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Steps is new Ricemath_Dynamics.Piecewise;
   Four  : constant Real := 4.0;
   Eight : constant Real := 8.0;

   function Fail (Name, Reason : String) return Status
   is (Ok => False, Failure => Invalid (Name, Reason));
   function Bad (Name, Reason : String) return Real_Result
   is (Ok => False, Failure => Invalid (Name, Reason));
   function Bad_Pair (Name, Reason : String) return Pair_Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Positive_Ok (V : Real) return Boolean
   is (Is_Finite (V) and then V > Zero);
   function Non_Negative_Ok (V : Real) return Boolean
   is (Is_Finite (V) and then V >= Zero);

   --  The first Len values are present and finite (Rust finite_prefix).
   function Finite_Prefix
     (Name : String; V : Vector; Len : Natural) return Status is
   begin
      if V'Length < Len then
         return Fail (Name, "slice too short");
      end if;
      for I in V'First .. V'First + Len - 1 loop
         if not Is_Finite (V (I)) then
            return Fail (Name, "must be finite");
         end if;
      end loop;
      return (Ok => True);
   end Finite_Prefix;

   function Short (Name : String; V : Vector; Len : Natural) return Status
   is (if V'Length < Len then Fail (Name, "too short") else (Ok => True));

   function Participation
     (M : Vector; N : Natural; Phi, Iota : Vector) return Pair_Result
   is
      NN      : constant Long_Long_Integer :=
        Long_Long_Integer (N) * Long_Long_Integer (N);
      Checked : Status;
      Ln, Mn  : Real := Zero;
      Mi, Mf  : Real;
      Gamma   : Real;
   begin
      if N = 0 then
         return Bad_Pair ("n", "must be at least 1");
      elsif Long_Long_Integer (M'Length) < NN then
         return Bad_Pair ("m", "slice too short");
      end if;
      Checked := Finite_Prefix ("m", M, N * N);
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      end if;
      Checked := Finite_Prefix ("phi", Phi, N);
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      end if;
      Checked := Finite_Prefix ("iota", Iota, N);
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      end if;
      for I in 0 .. N - 1 loop
         Mi := Zero;
         Mf := Zero;
         for J in 0 .. N - 1 loop
            Mi := Mi + M (M'First + I * N + J) * Iota (Iota'First + J);
            Mf := Mf + M (M'First + I * N + J) * Phi (Phi'First + J);
         end loop;
         Ln := Ln + Phi (Phi'First + I) * Mi;
         Mn := Mn + Phi (Phi'First + I) * Mf;
      end loop;
      if Mn <= Zero then
         return Bad_Pair ("phi", "modal mass must be positive");
      end if;
      Gamma := Ln / Mn;
      return (Ok => True, Value => [Gamma, Gamma * Ln]);
   end Participation;

   --  The largest magnitude of r, or the error (Rust response_scale).
   function Scale (R : Vector) return Real_Result is
      Big : Real := Zero;
   begin
      if R'Length = 0 then
         return Bad ("r", "must not be empty");
      end if;
      for V of R loop
         if not Is_Finite (V) then
            return Bad ("r", "must be finite");
         end if;
         Big := Max (Big, Abs_Value (V));
      end loop;
      return (Ok => True, Value => Big);
   end Scale;

   function Srss (R : Vector) return Real_Result is
      Big    : constant Real_Result := Scale (R);
      Acc, Q : Real := Zero;
   begin
      if not Big.Ok then
         return Big;
      elsif Big.Value = Zero then
         return (Ok => True, Value => Zero);
      end if;
      for V of R loop
         Q := V / Big.Value;
         Acc := Acc + Q * Q;
      end loop;
      return (Ok => True, Value => Math.Sqrt (Acc) * Big.Value);
   end Srss;

   function Correlation (Beta, Zeta : Real) return Real is
      D   : constant Real := (One - Beta) * (One + Beta);
      Num : constant Real :=
        Eight * Zeta * Zeta * (One + Beta) * (Beta * Math.Sqrt (Beta));
   begin
      return
        Num
        / (D * D + Four * Zeta * Zeta * Beta * ((One + Beta) * (One + Beta)));
   end Correlation;

   function Cqc_Correlation (Beta, Zeta : Real) return Real_Result is
   begin
      if not Positive_Ok (Beta) then
         return Bad ("beta", "must be finite and greater than 0");
      elsif not Positive_Ok (Zeta) then
         return Bad ("zeta", "must be finite and greater than 0");
      end if;
      declare
         Rho : constant Real := Correlation (Beta, Zeta);
      begin
         if Is_Finite (Rho) then
            return (Ok => True, Value => Rho);
         end if;
      end;
      --  An intermediate overflowed: divide by (1 + beta)**2 * beta.
      declare
         One_B : constant Real := One + Beta;
         W     : constant Real := One - Beta;
         Z2    : constant Real := Zeta * Zeta;
         Den   : constant Real := (W * W) * (One_B / Beta) + Four * Z2;
         Num   : constant Real := Eight * Z2 * (Math.Sqrt (Beta) / One_B);
         Rho   : constant Real := Num / Den;
      begin
         if Is_Finite (Rho) then
            return (Ok => True, Value => Rho);
         end if;
         return Bad ("zeta", "correlation is not representable");
      end;
   end Cqc_Correlation;

   function Cqc (R, Omega : Vector; Zeta : Real) return Real_Result is
      Big         : constant Real_Result := Scale (R);
      Acc, Qi, Qj : Real := Zero;
   begin
      if not Big.Ok then
         return Big;
      elsif Omega'Length /= R'Length then
         return Bad ("omega", "length must equal r length");
      end if;
      for W of Omega loop
         if not Positive_Ok (W) then
            return Bad ("omega", "must be finite and greater than 0");
         end if;
      end loop;
      if not Positive_Ok (Zeta) then
         return Bad ("zeta", "must be finite and greater than 0");
      elsif Big.Value = Zero then
         return (Ok => True, Value => Zero);
      end if;
      for I in 0 .. R'Length - 1 loop
         Qi := R (R'First + I) / Big.Value;
         for J in 0 .. R'Length - 1 loop
            Qj := R (R'First + J) / Big.Value;
            Acc :=
              Acc
              + Correlation
                  (Omega (Omega'First + J) / Omega (Omega'First + I), Zeta)
                * Qi
                * Qj;
         end loop;
      end loop;
      return (Ok => True, Value => Math.Sqrt (Max (Acc, Zero)) * Big.Value);
   end Cqc;

   function Check_History
     (Omega2, Phi, Gamma : Vector;
      N                  : Natural;
      Zeta               : Real;
      Ag                 : Vector;
      Dt                 : Real;
      Dof                : Natural;
      Work_Len, Out_Len  : Natural) return Status
   is
      NN : constant Long_Long_Integer :=
        Long_Long_Integer (N) * Long_Long_Integer (N);
      S  : Status;
   begin
      if N = 0 then
         return Fail ("n", "must be at least 1");
      end if;
      S := Short ("omega2", Omega2, N);
      if not S.Ok then
         return S;
      elsif Long_Long_Integer (Phi'Length) < NN then
         return Fail ("phi", "too short");
      end if;
      S := Short ("gamma", Gamma, N);
      if not S.Ok then
         return S;
      elsif Ag'Length = 0 then
         return Fail ("ag", "must not be empty");
      elsif Work_Len < Ag'Length then
         return Fail ("work", "must have at least one row per sample");
      elsif Out_Len < Ag'Length then
         return Fail ("out", "must have at least one value per sample");
      end if;
      for I in 0 .. N - 1 loop
         if not Positive_Ok (Omega2 (Omega2'First + I)) then
            return Fail ("omega2", "must be finite and greater than 0");
         end if;
      end loop;
      if Dof >= N then
         return Fail ("dof", "must be less than n");
      end if;
      S := Finite_Prefix ("phi", Phi, N * N);
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      S := Finite_Prefix ("gamma", Gamma, N);
      if not S.Ok then
         return S;
      elsif not Non_Negative_Ok (Zeta) then
         return Fail ("zeta", "must be finite and not negative");
      end if;
      for V of Ag loop
         if not Is_Finite (V) then
            return Fail ("ag", "must be finite");
         end if;
      end loop;
      if not Positive_Ok (Dt) then
         return Fail ("dt", "must be finite and greater than 0");
      end if;
      return (Ok => True);
   end Check_History;

   function Modal_Time_History
     (Omega2   : Vector;
      Phi      : Vector;
      N        : Natural;
      Gamma    : Vector;
      Zeta     : Real;
      Ag       : Vector;
      Dt       : Real;
      Dof      : Natural;
      Work     : in out Work_Array;
      Out_Data : in out Vector) return Status
   is
      Checked : constant Status :=
        Check_History
          (Omega2,
           Phi,
           Gamma,
           N,
           Zeta,
           Ag,
           Dt,
           Dof,
           Work'Length,
           Out_Data'Length);
      Count   : constant Natural := Ag'Length;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      declare
         Rows   : Steps.History (1 .. Count);
         Load   : Steps.Load_Array (1 .. Count);
         Done   : Status;
         Factor : Real;
      begin
         for K in 1 .. Count loop
            Load (K) := Ag (Ag'First + K - 1);
            Out_Data (Out_Data'First + K - 1) := Zero;
         end loop;
         for J in 0 .. N - 1 loop
            Done :=
              Steps.Piecewise_Exact
                ((Math.Sqrt (Omega2 (Omega2'First + J)), Zeta),
                 Dt,
                 Load,
                 [Zero, Zero],
                 Rows);
            if not Done.Ok then
               return Done;
            end if;
            Factor := Phi (Phi'First + J * N + Dof) * Gamma (Gamma'First + J);
            for K in 1 .. Count loop
               Work (Work'First + K - 1) := Row3 (Rows (K));
               Out_Data (Out_Data'First + K - 1) :=
                 Out_Data (Out_Data'First + K - 1) - Factor * Rows (K) (1);
            end loop;
         end loop;
      end;
      return (Ok => True);
   end Modal_Time_History;

   function Check_Frf_Inputs
     (Omega2, Phi, Load : Vector;
      N                 : Natural;
      Zeta, W           : Real;
      Out_Data          : Pair_Array;
      Ground            : Boolean) return Status
   is
      Name : constant String := (if Ground then "gamma" else "force");
      NN   : constant Long_Long_Integer :=
        Long_Long_Integer (N) * Long_Long_Integer (N);
      S    : Status;
      Wj   : Real;
   begin
      if N = 0 then
         return Fail ("n", "must be at least 1");
      end if;
      S := Short ("omega2", Omega2, N);
      if not S.Ok then
         return S;
      elsif Long_Long_Integer (Phi'Length) < NN then
         return Fail ("phi", "too short");
      end if;
      S := Short (Name, Load, N);
      if not S.Ok then
         return S;
      elsif Out_Data'Length < N then
         return Fail ("out", "slice too short");
      end if;
      for I in 0 .. N - 1 loop
         if not Positive_Ok (Omega2 (Omega2'First + I)) then
            return Fail ("omega2", "must be finite and greater than 0");
         end if;
      end loop;
      S := Finite_Prefix ("phi", Phi, N * N);
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      for I in 0 .. N - 1 loop
         if not Is_Finite (Load (Load'First + I)) then
            return Fail (Name, "must be finite");
         end if;
      end loop;
      if not Non_Negative_Ok (Zeta) then
         return Fail ("zeta", "must be finite and not negative");
      elsif not Non_Negative_Ok (W) then
         return Fail ("w", "must be finite and not negative");
      elsif Zeta = Zero then
         for I in 0 .. N - 1 loop
            Wj := Math.Sqrt (Omega2 (Omega2'First + I));
            if (Wj - W) * (Wj + W) = Zero then
               return Fail ("w", "undamped resonance");
            end if;
         end loop;
      end if;
      return (Ok => True);
   end Check_Frf_Inputs;

   function Run_Frf
     (Omega2, Phi, Load : Vector;
      N                 : Natural;
      Zeta, W           : Real;
      Out_Data          : in out Pair_Array;
      Ground            : Boolean) return Status
   is
      S                       : Status;
      Wj, D, Q, Sc, Re, Im, L : Real;
   begin
      S := Check_Frf_Inputs (Omega2, Phi, Load, N, Zeta, W, Out_Data, Ground);
      if not S.Ok then
         return S;
      end if;
      for I in 0 .. N - 1 loop
         Out_Data (Out_Data'First + I) := [Zero, Zero];
      end loop;
      for J in 0 .. N - 1 loop
         if Ground then
            L := -Load (Load'First + J);
         else
            L := Zero;
            for I in 0 .. N - 1 loop
               L := L + Phi (Phi'First + J * N + I) * Load (Load'First + I);
            end loop;
         end if;
         Wj := Math.Sqrt (Omega2 (Omega2'First + J));
         D := (Wj - W) * (Wj + W);
         Q := Two * Zeta * Wj * W;
         Sc := One / Hypot (D, Q);
         Re := D * Sc * Sc;
         Im := -Q * Sc * Sc;
         for I in 0 .. N - 1 loop
            declare
               P : constant Real := Phi (Phi'First + J * N + I);
               O : Pair renames Out_Data (Out_Data'First + I);
            begin
               O (1) := O (1) + P * L * Re;
               O (2) := O (2) + P * L * Im;
            end;
         end loop;
      end loop;
      return (Ok => True);
   end Run_Frf;

   function Modal_Force_Frf
     (Omega2   : Vector;
      Phi      : Vector;
      N        : Natural;
      Zeta     : Real;
      Force    : Vector;
      W        : Real;
      Out_Data : in out Pair_Array) return Status
   is (Run_Frf (Omega2, Phi, Force, N, Zeta, W, Out_Data, False));

   function Modal_Ground_Frf
     (Omega2   : Vector;
      Phi      : Vector;
      N        : Natural;
      Gamma    : Vector;
      Zeta     : Real;
      W        : Real;
      Out_Data : in out Pair_Array) return Status
   is (Run_Frf (Omega2, Phi, Gamma, N, Zeta, W, Out_Data, True));
end Ricemath_Dynamics.Modal;
