pragma Ada_2022;

with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Dynamics.Modes
  with SPARK_Mode => Off  --  float arithmetic and math functions
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Entry_Of (A : Vector; Order, Row, Col : Natural) return Real
   is (A (A'First + Row * Order + Col));

   procedure Put (A : in out Vector; Order, Row, Col : Natural; V : Real) is
   begin
      A (A'First + Row * Order + Col) := V;
   end Put;

   function Matrix_Check
     (A : Vector; Size : Natural; Name : String) return Status is
   begin
      if A'Length < Size then
         return (Ok => False, Failure => Invalid (Name, "slice is too short"));
      end if;
      for I in A'First .. A'First + Size - 1 loop
         if not Is_Finite (A (I)) then
            return (Ok => False, Failure => Invalid (Name, "must be finite"));
         end if;
      end loop;
      return (Ok => True);
   end Matrix_Check;

   function Cholesky (M : Vector; L : in out Vector; N : Natural) return Status
   is
      D, Sum, Pivot : Real;
   begin
      L := [others => Zero];
      for J in 0 .. N - 1 loop
         D := Entry_Of (M, N, J, J);
         Sum := Zero;
         for R in 0 .. J - 1 loop
            Sum := Sum + Entry_Of (L, N, J, R) * Entry_Of (L, N, J, R);
         end loop;
         D := D - Sum;
         if D <= Zero or else Is_NaN (D) then
            return (Ok => False, Failure => (Not_Positive_Definite, J));
         end if;
         Pivot := Math.Sqrt (D);
         Put (L, N, J, J, Pivot);
         for I in J + 1 .. N - 1 loop
            Sum := Zero;
            for R in 0 .. J - 1 loop
               Sum := Sum + Entry_Of (L, N, I, R) * Entry_Of (L, N, J, R);
            end loop;
            Put (L, N, I, J, (Entry_Of (M, N, I, J) - Sum) / Pivot);
         end loop;
      end loop;
      return (Ok => True);
   end Cholesky;

   --  A := L^-1 A L^-T, then made symmetric.
   procedure Transform (L : Vector; A : in out Vector; N : Natural) is
      Sum, V : Real;
   begin
      for J in 0 .. N - 1 loop
         for I in 0 .. N - 1 loop
            Sum := Zero;
            for R in 0 .. I - 1 loop
               Sum := Sum + Entry_Of (L, N, I, R) * Entry_Of (A, N, R, J);
            end loop;
            Put
              (A,
               N,
               I,
               J,
               (Entry_Of (A, N, I, J) - Sum) / Entry_Of (L, N, I, I));
         end loop;
      end loop;
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            Sum := Zero;
            for R in 0 .. J - 1 loop
               Sum := Sum + Entry_Of (A, N, I, R) * Entry_Of (L, N, J, R);
            end loop;
            Put
              (A,
               N,
               I,
               J,
               (Entry_Of (A, N, I, J) - Sum) / Entry_Of (L, N, J, J));
         end loop;
      end loop;
      for I in 0 .. N - 1 loop
         for J in I + 1 .. N - 1 loop
            V := (Entry_Of (A, N, I, J) + Entry_Of (A, N, J, I)) / Two;
            Put (A, N, I, J, V);
            Put (A, N, J, I, V);
         end loop;
      end loop;
   end Transform;

   procedure Columns
     (A : in out Vector; Order, Col_P, Col_Q : Natural; Cs, Sn : Real)
   is
      X, Y : Real;
   begin
      for R in 0 .. Order - 1 loop
         X := Entry_Of (A, Order, R, Col_P);
         Y := Entry_Of (A, Order, R, Col_Q);
         Put (A, Order, R, Col_P, Cs * X - Sn * Y);
         Put (A, Order, R, Col_Q, Sn * X + Cs * Y);
      end loop;
   end Columns;

   procedure Rotate (A, V : in out Vector; N, P, Q : Natural; X : Real) is
      Th           : constant Real :=
        (Entry_Of (A, N, Q, Q) - Entry_Of (A, N, P, P)) / (Two * X);
      T            : Real := One / (abs Th + Math.Sqrt (Th * Th + One));
      C, S, Xr, Yr : Real;
   begin
      if Th < Zero then
         T := -T;
      end if;
      C := One / Math.Sqrt (T * T + One);
      S := T * C;
      Columns (A, N, P, Q, C, S);
      for R in 0 .. N - 1 loop
         Xr := Entry_Of (A, N, P, R);
         Yr := Entry_Of (A, N, Q, R);
         Put (A, N, P, R, C * Xr - S * Yr);
         Put (A, N, Q, R, S * Xr + C * Yr);
      end loop;
      Put (A, N, P, Q, Zero);
      Put (A, N, Q, P, Zero);
      Columns (V, N, P, Q, C, S);
   end Rotate;

   function Jacobi (A, V : in out Vector; N : Natural) return Status is
      Norm2, Off, X : Real := Zero;
   begin
      V := [others => Zero];
      for I in 0 .. N - 1 loop
         Put (V, N, I, I, One);
      end loop;
      for E of A loop
         Norm2 := Norm2 + E * E;
      end loop;
      for Sweep in 1 .. 30 loop
         Off := Zero;
         for P in 0 .. N - 1 loop
            for Q in P + 1 .. N - 1 loop
               X := Entry_Of (A, N, P, Q);
               Off := Off + X * X;
            end loop;
         end loop;
         if Off <= (Epsilon * Epsilon) * Norm2 then
            return (Ok => True);
         end if;
         for P in 0 .. N - 1 loop
            for Q in P + 1 .. N - 1 loop
               X := Entry_Of (A, N, P, Q);
               if X /= Zero then
                  Rotate (A, V, N, P, Q, X);
               end if;
            end loop;
         end loop;
      end loop;
      return (Ok => False, Failure => (Not_Converged, 30));
   end Jacobi;

   --  Back substitution, sort by omega2 (insertion), and the sign rule.
   procedure Finish
     (L, V : Vector; N : Natural; Omega2 : in out Vector; Phi : in out Vector)
   is
      Sum, Max_Abs, T : Real;
      I               : Integer;
      First_Big       : Integer;
   begin
      for J in 0 .. N - 1 loop
         for I in reverse 0 .. N - 1 loop
            Sum := Zero;
            for R in I + 1 .. N - 1 loop
               Sum := Sum + Entry_Of (L, N, R, I) * Entry_Of (Phi, N, J, R);
            end loop;
            Put
              (Phi,
               N,
               J,
               I,
               (Entry_Of (V, N, I, J) - Sum) / Entry_Of (L, N, I, I));
         end loop;
      end loop;
      for J in 1 .. N - 1 loop
         I := J;
         while I > 0
           and then Omega2 (Omega2'First + I) < Omega2 (Omega2'First + I - 1)
         loop
            T := Omega2 (Omega2'First + I);
            Omega2 (Omega2'First + I) := Omega2 (Omega2'First + I - 1);
            Omega2 (Omega2'First + I - 1) := T;
            for R in 0 .. N - 1 loop
               T := Entry_Of (Phi, N, I, R);
               Put (Phi, N, I, R, Entry_Of (Phi, N, I - 1, R));
               Put (Phi, N, I - 1, R, T);
            end loop;
            I := I - 1;
         end loop;
      end loop;
      for Mode in 0 .. N - 1 loop
         Max_Abs := Zero;
         for R in 0 .. N - 1 loop
            Max_Abs := Max (Max_Abs, abs Entry_Of (Phi, N, Mode, R));
         end loop;
         First_Big := -1;
         for R in 0 .. N - 1 loop
            if Two * abs Entry_Of (Phi, N, Mode, R) >= Max_Abs then
               First_Big := R;
               exit;
            end if;
         end loop;
         if First_Big >= 0 and then Entry_Of (Phi, N, Mode, First_Big) < Zero
         then
            for R in 0 .. N - 1 loop
               Put (Phi, N, Mode, R, -Entry_Of (Phi, N, Mode, R));
            end loop;
         end if;
      end loop;
   end Finish;

   function Modes
     (K, M   : Vector;
      N      : Natural;
      Omega2 : in out Vector;
      Phi    : in out Vector;
      Work   : in out Vector) return Status
   is
      Size  : constant Natural :=
        (if N > 0 and then N <= (Natural'Last / 3) / N then N * N else 0);
      Steps : array (1 .. 2) of Status;
   begin
      if Size = 0 then
         return
           (Ok      => False,
            Failure =>
              Invalid ("n", "order must be positive and fit in usize"));
      end if;
      Steps := [Matrix_Check (K, Size, "k"), Matrix_Check (M, Size, "m")];
      for S of Steps loop
         if not S.Ok then
            return S;
         end if;
      end loop;
      if Omega2'Length < N then
         return
           (Ok => False, Failure => Invalid ("omega2", "slice is too short"));
      elsif Phi'Length < Size then
         return
           (Ok => False, Failure => Invalid ("phi", "slice is too short"));
      elsif Work'Length < Modes_Work_Len (N) then
         return
           (Ok => False, Failure => Invalid ("work", "slice is too short"));
      end if;
      declare
         W  : constant Integer := Work'First;
         L  : Vector renames Work (W .. W + Size - 1);
         A  : Vector renames Work (W + Size .. W + 2 * Size - 1);
         V  : Vector renames Work (W + 2 * Size .. W + 3 * Size - 1);
         S  : Status := Cholesky (M, L, N);
         Ph : Vector renames Phi (Phi'First .. Phi'First + Size - 1);
      begin
         if not S.Ok then
            return S;
         end if;
         for I in 0 .. Size - 1 loop
            A (A'First + I) := K (K'First + I);
         end loop;
         Transform (L, A, N);
         S := Jacobi (A, V, N);
         if not S.Ok then
            return S;
         end if;
         for J in 0 .. N - 1 loop
            Omega2 (Omega2'First + J) := Entry_Of (A, N, J, J);
         end loop;
         Finish (L, V, N, Omega2, Ph);
      end;
      return (Ok => True);
   end Modes;
end Ricemath_Dynamics.Modes;
