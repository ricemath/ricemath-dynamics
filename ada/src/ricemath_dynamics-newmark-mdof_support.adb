with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Dynamics.Newmark.Mdof_Support with
    SPARK_Mode => Off  --  matrix float arithmetic and square roots
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Cell (A : Vector; N, I, J : Natural) return Real
   is (A (A'First + I * N + J));
   function Input_Check
     (Name : String; A : Vector; Length : Natural) return Status is
   begin
      if A'Length /= Length then
         return (Ok => False, Failure => Invalid (Name, "incorrect length"));
      end if;
      for V of A loop
         if not Is_Finite (V) then
            return (Ok => False, Failure => Invalid (Name, "must be finite"));
         end if;
      end loop;
      return (Ok => True);
   end Input_Check;
   function Factor (A : in out Vector; N : Positive) return Status is
      Sum, Pivot, Diagonal : Real;
   begin
      for J in 0 .. N - 1 loop
         Sum := Zero;
         for R in 0 .. J - 1 loop
            Sum := Sum + Cell (A, N, J, R) * Cell (A, N, J, R);
         end loop;
         Pivot := Cell (A, N, J, J) - Sum;
         if Pivot <= Zero or else Is_NaN (Pivot) then
            return (Ok => False, Failure => (Not_Positive_Definite, J));
         end if;
         Diagonal := Math.Sqrt (Pivot);
         A (A'First + J * N + J) := Diagonal;
         for I in J + 1 .. N - 1 loop
            Sum := Zero;
            for R in 0 .. J - 1 loop
               Sum := Sum + Cell (A, N, I, R) * Cell (A, N, J, R);
            end loop;
            A (A'First + I * N + J) :=
              (Cell (A, N, I, J) - Sum) / Diagonal;
         end loop;
      end loop;
      return (Ok => True);
   end Factor;
   procedure Solve (A : Vector; N : Positive; X : in out Vector) is
      Sum : Real;
   begin
      for I in 0 .. N - 1 loop
         Sum := Zero;
         for J in 0 .. I - 1 loop
            Sum := Sum + Cell (A, N, I, J) * X (X'First + J);
         end loop;
         X (X'First + I) :=
           (X (X'First + I) - Sum) / Cell (A, N, I, I);
      end loop;
      for I in reverse 0 .. N - 1 loop
         Sum := Zero;
         for J in I + 1 .. N - 1 loop
            Sum := Sum + Cell (A, N, J, I) * X (X'First + J);
         end loop;
         X (X'First + I) :=
           (X (X'First + I) - Sum) / Cell (A, N, I, I);
      end loop;
   end Solve;
end Ricemath_Dynamics.Newmark.Mdof_Support;
