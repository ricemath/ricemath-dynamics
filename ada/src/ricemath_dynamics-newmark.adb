with Ricemath_Dynamics.Newmark.Mdof_Support;

package body Ricemath_Dynamics.Newmark
  with SPARK_Mode => Off  --  time-step float arithmetic
is
   function Newmark_Mdof_Work_Len (N : Natural) return Natural is
   begin
      if N = Natural'Last or else N > (Natural'Last / 2) / (N + 1) then
         return Natural'Last;
      end if;
      return N * (N + 1) * 2;
   end Newmark_Mdof_Work_Len;
   function Newmark_Mdof
     (M, C, K      : Load_Array;
      N            : Natural;
      Dt           : Real;
      P, U0, V0    : Load_Array;
      Work, Output : in out Load_Array) return Status
   is
      package Support is new Mdof_Support;
      S  : Status;
      NN : Natural;
      function Cell (A : Load_Array; I : Natural) return Real
      is (A (A'First + I));
      function Matrix_Check (Name : String; A : Load_Array) return Status is
         Check : constant Status := Support.Input_Check (Name, A, NN);
      begin
         if not Check.Ok then
            return Check;
         end if;
         for I in 0 .. N - 1 loop
            for J in 0 .. N - 1 loop
               if Cell (A, I * N + J) /= Cell (A, J * N + I) then
                  return
                    (Ok      => False,
                     Failure => Invalid (Name, "must be symmetric"));
               end if;
            end loop;
         end loop;
         return (Ok => True);
      end Matrix_Check;
      function Validate return Status is
      begin
         if N = 0 or else Newmark_Mdof_Work_Len (N) = Natural'Last then
            return
              (Ok => False, Failure => Invalid ("n", "invalid matrix order"));
         end if;
         NN := N * N;
         S := Matrix_Check ("m", M);
         if S.Ok then
            S := Matrix_Check ("c", C);
         end if;
         if S.Ok then
            S := Matrix_Check ("k", K);
         end if;
         if not S.Ok then
            return S;
         elsif not Is_Finite (Dt) or else Dt <= Zero then
            return
              (Ok      => False,
               Failure => Invalid ("dt", "must be finite and greater than 0"));
         elsif P'Length = 0 or else P'Length mod N /= 0 then
            return
              (Ok      => False,
               Failure =>
                 Invalid ("p", "must contain complete nonempty rows"));
         end if;
         S := Support.Input_Check ("p", P, P'Length);
         if S.Ok then
            S := Support.Input_Check ("u0", U0, N);
         end if;
         if S.Ok then
            S := Support.Input_Check ("v0", V0, N);
         end if;
         if not S.Ok then
            return S;
         elsif Work'Length < Newmark_Mdof_Work_Len (N) then
            return (Ok => False, Failure => Invalid ("work", "too short"));
         elsif P'Length > Output'Length / 3 then
            return (Ok => False, Failure => Invalid ("out", "too short"));
         end if;
         return (Ok => True);
      end Validate;
   begin
      S := Validate;
      if not S.Ok then
         return S;
      end if;
      declare
         W           : constant Integer := Work'First;
         Mass        : Load_Array renames Work (W .. W + NN - 1);
         Effective   : Load_Array renames Work (W + NN .. W + 2 * NN - 1);
         RHS         : Load_Array renames
           Work (W + 2 * NN .. W + 2 * NN + N - 1);
         Acc         : Load_Array renames
           Work (W + 2 * NN + N .. W + 2 * NN + 2 * N - 1);
         Four        : constant Real := Two * Two;
         B           : constant Real := Four / (Dt * Dt);
         D           : constant Real := Four / Dt;
         E           : constant Real := Two / Dt;
         Slot        : Integer := Output'First;
         Prev        : Integer;
         Sum, Change : Real;
      begin
         Mass := M;
         for I in 0 .. NN - 1 loop
            Effective (Effective'First + I) :=
              Cell (K, I) + E * Cell (C, I) + B * Cell (M, I);
         end loop;
         S := Support.Factor (Mass, N);
         if S.Ok then
            S := Support.Factor (Effective, N);
         end if;
         if not S.Ok then
            return S;
         end if;
         for I in 0 .. N - 1 loop
            Sum := Zero;
            for J in 0 .. N - 1 loop
               Sum := Sum + Cell (C, I * N + J) * Cell (V0, J);
            end loop;
            Acc (Acc'First + I) := Cell (P, I) - Sum;
            Sum := Zero;
            for J in 0 .. N - 1 loop
               Sum := Sum + Cell (K, I * N + J) * Cell (U0, J);
            end loop;
            Acc (Acc'First + I) := Cell (Acc, I) - Sum;
         end loop;
         Support.Solve (Mass, N, Acc);
         Output (Slot .. Slot + N - 1) := U0;
         Output (Slot + N .. Slot + 2 * N - 1) := V0;
         Output (Slot + 2 * N .. Slot + 3 * N - 1) := Acc;
         for Step in 1 .. P'Length / N - 1 loop
            Prev := Slot;
            Slot := Slot + 3 * N;
            for I in 0 .. N - 1 loop
               Sum := Cell (P, Step * N + I);
               for J in 0 .. N - 1 loop
                  Sum :=
                    Sum
                    + Cell (M, I * N + J)
                      * (B
                         * Output (Prev + J)
                         + D * Output (Prev + N + J)
                         + Output (Prev + 2 * N + J))
                    + Cell (C, I * N + J)
                      * (E * Output (Prev + J) + Output (Prev + N + J));
               end loop;
               RHS (RHS'First + I) := Sum;
            end loop;
            Support.Solve (Effective, N, RHS);
            Output (Slot .. Slot + N - 1) := RHS;
            for J in 0 .. N - 1 loop
               Change := Output (Slot + J) - Output (Prev + J);
               Output (Slot + N + J) := E * Change - Output (Prev + N + J);
               Output (Slot + 2 * N + J) :=
                 B
                 * Change
                 - D * Output (Prev + N + J)
                 - Output (Prev + 2 * N + J);
            end loop;
         end loop;
         for I in Output'First .. Output'First + 3 * P'Length - 1 loop
            if not Is_Finite (Output (I)) then
               return
                 (Ok      => False,
                  Failure => Invalid ("result", "must be finite"));
            end if;
         end loop;
      end;
      return (Ok => True);
   end Newmark_Mdof;
   function Positive_Check (Name : String; Value : Real) return Status is
   begin
      if not Is_Finite (Value) or else Value <= Zero then
         return
           (Ok      => False,
            Failure => Invalid (Name, "must be finite and greater than 0"));
      end if;
      return (Ok => True);
   end Positive_Check;
   procedure March
     (Sys             : Sdof;
      Gamma, Beta, Dt : Real;
      P               : Load_Array;
      Init            : Initial_State;
      Out_Rows        : in out History)
   is
      Sigma          : constant Real := Sys.Zeta * Sys.Omega;
      W2             : constant Real := Sys.Omega * Sys.Omega;
      U              : Real := Init (1);
      V              : Real := Init (2);
      A              : Real := P (P'First) - Two * Sigma * V - W2 * U;
      C1             : constant Real := One / (Beta * Dt * Dt);
      C2             : constant Real := One / (Beta * Dt);
      C3             : constant Real := One / (Two * Beta) - One;
      C4             : constant Real := Gamma / (Beta * Dt);
      C5             : constant Real := Gamma / Beta - One;
      C6             : constant Real := Dt * (Gamma / (Two * Beta) - One);
      KH             : constant Real := W2 + Two * Sigma * C4 + C1;
      PH, UN, AN, VN : Real;
      Slot           : Integer := Out_Rows'First;
   begin
      Out_Rows (Slot) := [U, V, A];
      for I in P'Range loop
         if I /= P'First then
            PH :=
              P (I)
              + (C1 * U + C2 * V + C3 * A)
              + Two * Sigma * (C4 * U + C5 * V + C6 * A);
            UN := PH / KH;
            AN := C1 * (UN - U) - C2 * V - C3 * A;
            VN := V + Dt * ((One - Gamma) * A + Gamma * AN);
            U := UN;
            V := VN;
            A := AN;
            Slot := Slot + 1;
            Out_Rows (Slot) := [U, V, A];
         end if;
      end loop;
   end March;
   function Newmark
     (Sys             : Sdof;
      Gamma, Beta, Dt : Real;
      P               : Load_Array;
      Init            : Initial_State;
      Out_Rows        : in out History) return Status
   is
      S : Status := Positive_Check ("gamma", Gamma);
   begin
      if S.Ok then
         S := Positive_Check ("beta", Beta);
      end if;
      if S.Ok then
         S := Positive_Check ("dt", Dt);
      end if;
      if not S.Ok then
         return S;
      elsif P'Length = 0 then
         return (Ok => False, Failure => Invalid ("p", "must not be empty"));
      end if;
      for Sample of P loop
         if not Is_Finite (Sample) then
            return (Ok => False, Failure => Invalid ("p", "must be finite"));
         end if;
      end loop;
      if not Is_Finite (Init (1)) then
         return (Ok => False, Failure => Invalid ("u0", "must be finite"));
      elsif not Is_Finite (Init (2)) then
         return (Ok => False, Failure => Invalid ("v0", "must be finite"));
      elsif Out_Rows'Length < P'Length then
         return
           (Ok      => False,
            Failure => Invalid ("out", "must have at least p.len() rows"));
      elsif not Is_Finite (Sys.Omega * Sys.Omega) then
         return
           (Ok      => False,
            Failure => Invalid ("omega", "omega squared must be finite"));
      end if;
      March (Sys, Gamma, Beta, Dt, P, Init, Out_Rows);
      return (Ok => True);
   end Newmark;

   function Newmark_Bilinear
     (Sys                        : Sdof;
      Yield_Force, Hardening, Dt : Real;
      P                          : Load_Array;
      Out_Rows                   : in out Row4_Array) return Status
   is
      S : Status := Positive_Check ("yield_force", Yield_Force);
   begin
      if S.Ok and then not Is_Finite (Hardening) then
         S :=
           (Ok => False, Failure => Invalid ("hardening", "must be finite"));
      end if;
      if S.Ok and then (Hardening < Zero or else Hardening > One) then
         S :=
           (Ok      => False,
            Failure => Invalid ("hardening", "must be in [0, 1]"));
      end if;
      if S.Ok then
         S := Positive_Check ("dt", Dt);
      end if;
      if not S.Ok then
         return S;
      elsif P'Length = 0 then
         return (Ok => False, Failure => Invalid ("p", "must not be empty"));
      end if;
      for Sample of P loop
         if not Is_Finite (Sample) then
            return (Ok => False, Failure => Invalid ("p", "must be finite"));
         end if;
      end loop;
      if Out_Rows'Length < P'Length then
         return
           (Ok      => False,
            Failure => Invalid ("out", "must have at least p.len() rows"));
      end if;
      declare
         K                            : constant Real := Sys.Omega * Sys.Omega;
         C                            : constant Real :=
           Two * Sys.Zeta * Sys.Omega;
         C1                           : constant Real :=
           From_F64 (4.0) / (Dt * Dt);
         C2                           : constant Real := From_F64 (4.0) / Dt;
         C4                           : constant Real := Two / Dt;
         Dynamic                      : constant Real := C1 + C * C4;
         U, V                         : Real := Zero;
         A                            : Real := P (P'First);
         Plastic                      : Real := Zero;
         Slot                         : Integer := Out_Rows'First;
         PH, Off                      : Real;
         UN, AN, VN, FS, Trial, Limit : Real;
      begin
         Out_Rows (Slot) := [U, V, A, Zero];
         for I in P'Range loop
            if I /= P'First then
               PH := P (I) + (C1 * U + C2 * V + A) + C * (C4 * U + V);
               Off := (One - Hardening) * K * Plastic;
               UN := (PH + Off) / (Dynamic + K);
               Trial := K * (UN - Plastic);
               if Abs_Value (Trial) > Yield_Force then
                  Limit :=
                    (if Trial > Zero then Yield_Force else -Yield_Force);
                  UN :=
                    (PH - (One - Hardening) * Limit)
                    / (Dynamic + Hardening * K);
                  Plastic := UN - Limit / K;
                  FS := Hardening * K * UN + (One - Hardening) * Limit;
               else
                  FS := K * UN - Off;
               end if;
               AN := C1 * (UN - U) - C2 * V - A;
               VN := V + Dt * Half * (A + AN);
               U := UN;
               V := VN;
               A := AN;
               Slot := Slot + 1;
               Out_Rows (Slot) := [U, V, A, FS];
            end if;
         end loop;
      end;
      return (Ok => True);
   end Newmark_Bilinear;
end Ricemath_Dynamics.Newmark;
