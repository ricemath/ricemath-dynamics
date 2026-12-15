pragma Ada_2022;

with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Exceptions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Dynamics.Free;
with Ricemath_Dynamics.Central;

procedure Dynamics_Tests is
   package Core is new Ricemath_Dynamics (Real);
   package Free is new Core.Free;
   package Central is new Core.Central;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   use Core;
   use type Free.State;
   use Fixture_Reader;
   Records : constant Table := Read ("../tests/fixtures/records.tsv");
   NaN     : constant Real := Real (Number ("nan"));
   Inf     : constant Real := Real (Number ("inf"));
   type Values is array (Positive range <>) of Real;

   function Split (S : String) return Values is
      V     : Values (1 .. 6001);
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

   function Load (Name : String; N : Natural) return Central.Load_Array is
      P : Central.Load_Array (1 .. N) := [others => 0.0];
   begin
      for R of Records.Rows loop
         if To_String (R (1)) = Name then
            declare
               V : constant Values := Split (To_String (R (2)));
            begin
               for I in P'Range loop
                  P (I) := V (I);
               end loop;
            end;
         end if;
      end loop;
      return P;
   end Load;

   function Evaluate (R : Row) return Free.State_Result is
      A   : constant Values := Split (To_String (R (4)));
      Sys : constant Sdof := (A (1), A (2));
   begin
      --  The Rust replay first constructs Sdof; this row uses its record type.
      if not Is_Finite (Sys.Omega) or else Sys.Omega <= 0.0 then
         return
           (Ok      => False,
            Failure => Invalid ("omega", "must be finite and greater than 0"));
      elsif not Is_Finite (Sys.Zeta) or else Sys.Zeta < 0.0 then
         return
           (Ok      => False,
            Failure => Invalid ("zeta", "must be finite and not negative"));
      end if;
      if To_String (R (1)) = "free_response" then
         return Free.Free_Response (Sys, A (3), A (4), A (5));
      end if;
      declare
         N        : constant Natural := Natural (A (6));
         P        : constant Central.Load_Array := Load (To_String (R (5)), N);
         Short    : constant Boolean := To_String (R (3)) = "short_out";
         Out_Rows : Central.History (1 .. N - Boolean'Pos (Short));
         Status   : constant Central.Step_Result :=
           Central.Central_Difference
             (Sys, A (3), P, [A (4), A (5)], Out_Rows);
         Index    : constant Natural := Natural'Value (To_String (R (6)));
      begin
         if not Status.Ok then
            return (Ok => False, Failure => Status.Failure);
         end if;
         return (Ok => True, Value => Free.State (Out_Rows (Index / 3 + 1)));
      end;
   exception
      when E : others =>
         raise Program_Error
           with
             To_String (R (1))
             & " "
             & To_String (R (3))
             & ": "
             & Ada.Exceptions.Exception_Message (E);
   end Evaluate;

   procedure Check_Value (R : Row; Result : Free.State_Result) is
      J          : constant Positive :=
        Natural'Value (To_String (R (6))) mod 3 + 1;
      Y          : constant Long_Float := Long_Float (Result.Value (J));
      O          : constant Long_Float := Number (To_String (R (8)));
      Scale      : constant Long_Float := Number (To_String (R (9)));
      K          : constant Long_Float := Number (To_String (R (10)));
      Label_Text : constant String :=
        To_String (R (1)) & " " & To_String (R (3)) & " " & To_String (R (6));
   begin
      Assert
        (Fixture_Replay.Route_O (Y, O, Scale, K, Long_Float (Epsilon)),
         Label_Text & " O");
      if To_String (R (11)) /= "-" then
         Assert
           (Fixture_Replay.Route_X
              (Y,
               Number (To_String (R (11))),
               O,
               Scale,
               K,
               Long_Float (Epsilon)),
            Label_Text & " X");
      end if;
   end Check_Value;

   --  Given each fixture row, when replayed, then O, X and errors pass.
   procedure Replay is
      Path                 : constant String :=
        (if Real'Machine_Mantissa = 24 then "cases_f32.tsv" else "cases.tsv");
      Data                 : constant Table :=
        Read ("../tests/fixtures/" & Path);
      type Counts is array (Boolean) of Natural;
      Rows, Errors, X_Rows : Counts := [others => 0];
   begin
      for R of Data.Rows loop
         if To_String (R (1)) in "free_response" | "central_difference" then
            declare
               Result     : constant Free.State_Result := Evaluate (R);
               Expected   : constant String := To_String (R (7));
               Is_Free    : constant Boolean :=
                 To_String (R (1)) = "free_response";
               Label_Text : constant String :=
                 To_String (R (1)) & " " & To_String (R (3));
            begin
               Rows (Is_Free) := Rows (Is_Free) + 1;
               Assert
                 (Result.Ok = (Expected = "-"), Label_Text & " result kind");
               if not Result.Ok then
                  Errors (Is_Free) := Errors (Is_Free) + 1;
                  Assert
                    ((if Result.Failure.Kind = Unstable
                      then "Unstable"
                      elsif Result.Failure.Kind = Invalid_Input
                      then
                        "InvalidInput:" & Names.To_String (Result.Failure.Name)
                      else "unexpected error kind")
                     = Expected,
                     Label_Text & " error");
               else
                  Check_Value (R, Result);
                  if To_String (R (11)) /= "-" then
                     X_Rows (Is_Free) := X_Rows (Is_Free) + 1;
                  end if;
               end if;
            end;
         end if;
      end loop;
      Assert (Rows (True) = 605 and Errors (True) = 5, "free row counts");
      Assert (X_Rows (True) = 600, "free X coverage");
      Assert (Rows (False) = 129 and Errors (False) = 3, "central row counts");
      Assert (X_Rows (False) > 0, "central X coverage");
   end Replay;

   --  Given an undamped state, when evolved, then energy stays constant.
   procedure Free_Properties is
      Times : constant Values := [0.1, 1.0, 7.5, 40.0];
      E0    : constant Real := 0.5 * 2.0**2 + 0.5 * 9.0 * Real (0.4)**2;
      Tol   : constant Real := 512.0 * Epsilon;
   begin
      for Time of Times loop
         declare
            R : constant Free.State_Result :=
              Free.Free_Response ((3.0, 0.0), 0.4, 2.0, Time);
            U : constant Real := R.Value (1);
            V : constant Real := R.Value (2);
         begin
            Assert
              (abs (0.5 * V * V + 0.5 * 9.0 * U * U - E0) < Tol * E0,
               "energy");
            Assert (abs (R.Value (3) + 9.0 * U) < Tol, "equilibrium");
         end;
      end loop;
      declare
         Mid    : constant Free.State_Result :=
           Free.Free_Response ((2.0, 1.0), 1.0, -0.5, 1.3);
         Offset : constant Real := Real (1.0E-9);
         Lo     : constant Free.State_Result :=
           Free.Free_Response ((2.0, 1.0 - Offset), 1.0, -0.5, 1.3);
         Hi     : constant Free.State_Result :=
           Free.Free_Response ((2.0, 1.0 + Offset), 1.0, -0.5, 1.3);
         Z      : constant Free.State_Result :=
           Free.Free_Response ((3.0, 1.0), 2.0, 0.0, 0.0);
      begin
         for J in Mid.Value'Range loop
            Assert
              (abs (Lo.Value (J) - Mid.Value (J)) < Real (1.0E-8) + Tol
               and abs (Hi.Value (J) - Mid.Value (J)) < Real (1.0E-8) + Tol,
               "critical");
         end loop;
         Assert (Z.Value = Free.State'[2.0, 0.0, -18.0], "critical at zero");
      end;
   end Free_Properties;
   --  Given either side of the series boundary, then the response is continuous.
   procedure Branch_Continuity is
      Ratios : constant Values := [0.0, 0.5, 2.0];
      Offset : constant Real := 8.0 * Epsilon;
   begin
      for Z of Ratios loop
         declare
            Edge : constant Real := 0.25 / Math.Sqrt (abs (1.0 - Z * Z));
            Lo   : constant Free.State_Result :=
              Free.Free_Response ((1.0, Z), 1.0, 0.0, Edge * (1.0 - Offset));
            Hi   : constant Free.State_Result :=
              Free.Free_Response ((1.0, Z), 1.0, 0.0, Edge * (1.0 + Offset));
         begin
            for J in Lo.Value'Range loop
               Assert
                 (abs (Lo.Value (J) - Hi.Value (J)) < 128.0 * Epsilon,
                  "branch");
            end loop;
         end;
      end loop;
   end Branch_Continuity;

   --  Given a constant force, when marched, then static displacement is reached.
   procedure Static_Load is
      Sys : constant Sdof := (Tau, 0.05);
      P   : constant Central.Load_Array (1 .. 6001) := [others => Tau * Tau];
      H   : Central.History (1 .. 6001);
      R   : constant Central.Step_Result :=
        Central.Central_Difference (Sys, 0.01, P, [0.0, 0.0], H);
   begin
      Assert
        (R.Ok and then abs (H (6001) (1) - 1.0) < 1.0E-6 + 512.0 * Epsilon,
         "static deflection");
   end Static_Load;

   --  Given the boundary and larger dt, then Unstable gives 2/omega.
   procedure Stability is
      Steps : constant Values := [1.0, 2.0];
      H     : Central.History (-2 .. 0) := [others => [others => 9.0]];
   begin
      for Dt of Steps loop
         declare
            R : constant Central.Step_Result :=
              Central.Central_Difference
                ((2.0, 0.05), Dt, [0.0], [0.0, 0.0], H);
         begin
            Assert
              (not R.Ok
               and then R.Failure.Kind = Unstable
               and then R.Failure.Limit = 1.0,
               "stability limit");
         end;
      end loop;
      declare
         P : constant Central.Load_Array (7 .. 8) := [0.0, 1.0];
         R : constant Central.Step_Result :=
           Central.Central_Difference
             ((2.0, 0.05), Real (Long_Float'(1.99)) / 2.0, P, [1.0, 0.0], H);
      begin
         Assert
           (R.Ok
            and then Is_Finite (H (-2) (1))
            and then Is_Finite (H (-1) (1)),
            "below limit and different slice bounds");
         Assert (H (0) (1) = 9.0, "extra row untouched");
      end;
   end Stability;

   --  Given one load sample, when marched, then only the initial row is written.
   procedure Single_Sample is
      H : Central.History (-1 .. 0) := [others => [others => 9.0]];
      R : constant Central.Step_Result :=
        Central.Central_Difference
          ((2.0, 0.5), 0.25, [7 .. 7 => 3.0], [1.0, -2.0], H);
      use type Central.State;
   begin
      Assert (R.Ok, "single sample succeeds");
      Assert (H (-1) = Central.State'[1.0, -2.0, 3.0], "initial equilibrium");
      Assert
        (H (0) = Central.State'[others => 9.0], "whole extra row untouched");
   end Single_Sample;

   procedure Check_Error (R : Central.Step_Result; Name, Reason : String) is
   begin
      Assert
        (not R.Ok
         and then R.Failure.Kind = Invalid_Input
         and then Names.To_String (R.Failure.Name) = Name
         and then Names.To_String (R.Failure.Reason) = Reason,
         "error " & Name);
   end Check_Error;

   --  Given competing invalid inputs, then checks follow Rust argument order.
   procedure Input_Errors is
      Sys   : constant Sdof := (2.0, 0.05);
      Bad   : constant Values := [NaN, Inf, -Inf];
      Steps : constant Values := [0.0, -1.0, NaN, Inf, -Inf];
      H     : Central.History (1 .. 2) := [others => [others => 9.0]];
      Empty : Central.History (1 .. 0);
      P     : constant Central.Load_Array := [0.0, 1.0];
   begin
      for Dt of Steps loop
         Check_Error
           (Central.Central_Difference
              (Sys, Dt, [1 .. 0 => 0.0], [NaN, NaN], Empty),
            "dt",
            "must be finite and greater than 0");
      end loop;
      Check_Error
        (Central.Central_Difference (Sys, 1.0, [1 .. 0 => 0.0], [NaN, 0.0], H),
         "p",
         "must not be empty");
      for X of Bad loop
         declare
            V    : constant Free.State_Result :=
              Free.Free_Response (Sys, 0.0, X, -1.0);
            Time : constant Free.State_Result :=
              Free.Free_Response (Sys, 0.0, 0.0, X);
         begin
            Assert
              (not V.Ok
               and then Error_Text (V.Failure)
                        = "invalid input v0: must be finite",
               "free velocity order");
            Assert
              (not Time.Ok
               and then Error_Text (Time.Failure)
                        = "invalid input t: must be finite and not negative",
               "free nonfinite time");
         end;
         Check_Error
           (Central.Central_Difference (Sys, 1.0, [0.0, X], [X, X], Empty),
            "p",
            "must be finite");
         Check_Error
           (Central.Central_Difference (Sys, 1.0, P, [X, X], Empty),
            "u0",
            "must be finite");
         Check_Error
           (Central.Central_Difference (Sys, 1.0, P, [0.0, X], H),
            "v0",
            "must be finite");
      end loop;
      Check_Error
        (Central.Central_Difference ((1000.0, 0.0), 1.0, P, [0.0, 0.0], Empty),
         "out",
         "must hold one row per load sample");
      Assert (H (1) (1) = 9.0, "no writes on error");
   end Input_Errors;

   --  Given invalid free inputs, when checked, then order and text match Rust.
   procedure Free_Errors is
      Sys : constant Sdof := (2.0, 0.05);
   begin
      declare
         R        : constant Free.State_Result :=
           Free.Free_Response (Sys, NaN, NaN, -1.0);
         Overflow : constant Free.State_Result :=
           Free.Free_Response ((Real'Last, 0.0), 1.0, 0.0, 0.0);
      begin
         Assert
           (not R.Ok and then Names.To_String (R.Failure.Name) = "u0",
            "free order");
         Assert
           (not Overflow.Ok
            and then Error_Text (Overflow.Failure)
                     = "invalid input t: the response is not finite in the type",
            "free overflow");
      end;
   end Free_Errors;
begin
   Replay;
   Free_Properties;
   Branch_Continuity;
   Static_Load;
   Stability;
   Input_Errors;
   Free_Errors;
   Single_Sample;
end Dynamics_Tests;
