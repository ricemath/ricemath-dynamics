with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Dynamics.Newmark;
with Ricemath_Dynamics.Newmark.Mdof_Support;

procedure Newmark_Support_Tests is
   package Core is new Ricemath_Dynamics (Real);
   package N is new Core.Newmark;
   package Support is new N.Mdof_Support;
   use Core;
   use Support;
   --  Given element counts, when sized, then overflow saturates without raising.
   procedure Lengths is
   begin
      Assert (N.Newmark_Mdof_Work_Len (0) = 0, "empty workspace");
      Assert (N.Newmark_Mdof_Work_Len (1) = 4, "scalar workspace");
      Assert (N.Newmark_Mdof_Work_Len (2) = 12, "two DOF workspace");
      Assert
        (N.Newmark_Mdof_Work_Len (Natural'Last) = Natural'Last,
         "saturated workspace");
      Assert
        (N.Newmark_Mdof_Work_Len (Natural'Last / 2) = Natural'Last,
         "product overflow");
   end Lengths;
   --  Given a symmetric positive matrix, when solved, then A*x equals the RHS.
   procedure Solve_System is
      A : Vector (-4 .. -1) := [4.0, 2.0, 2.0, 5.0];
      X : Vector (7 .. 8) := [8.0, 12.0];
      S : constant Status := Factor (A, 2);
   begin
      Assert (S.Ok, "positive definite");
      Solve (A, 2, X);
      Assert
        (abs (4.0 * X (7) + 2.0 * X (8) - 8.0) <= 32.0 * Epsilon,
         "first equilibrium equation");
      Assert
        (abs (2.0 * X (7) + 5.0 * X (8) - 12.0) <= 64.0 * Epsilon,
         "second equilibrium equation");
   end Solve_System;
   --  Given invalid pivots, when factored, then the zero-based column is returned.
   procedure Pivots is
      A : Vector (1 .. 4) := [1.0, 2.0, 2.0, 1.0];
      S : Status := Factor (A, 2);
   begin
      Assert
        (not S.Ok
         and then S.Failure.Kind = Not_Positive_Definite
         and then S.Failure.Column = 1,
         "negative second pivot");
      A := [0.0, 0.0, 0.0, 1.0];
      S := Factor (A, 2);
      Assert (not S.Ok and then S.Failure.Column = 0, "zero pivot");
      A (1) := Real (Fixture_Reader.Number ("nan"));
      S := Factor (A, 2);
      Assert (not S.Ok and then S.Failure.Column = 0, "NaN pivot");
   end Pivots;
   --  Given bad lengths and nonfinite values, when checked, then length wins.
   procedure Inputs is
      A : constant Vector := [Real (Fixture_Reader.Number ("nan"))];
      S : Status := Input_Check ("m", A, 2);
   begin
      Assert
        (not S.Ok
         and then Names.To_String (S.Failure.Name) = "m"
         and then Names.To_String (S.Failure.Reason) = "incorrect length",
         "length precedes finiteness");
      S := Input_Check ("u0", A, 1);
      Assert
        (not S.Ok
         and then Names.To_String (S.Failure.Name) = "u0"
         and then Names.To_String (S.Failure.Reason) = "must be finite",
         "finite check");
      S := Input_Check ("v0", [1 .. 0 => 0.0], 0);
      Assert (S.Ok, "empty exact shape");
   end Inputs;
begin
   Lengths;
   Solve_System;
   Pivots;
   Inputs;
end Newmark_Support_Tests;
