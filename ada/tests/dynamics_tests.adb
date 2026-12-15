pragma Ada_2022;

with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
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
   use Fixture_Reader;
   Records : constant Table := Read ("../tests/fixtures/records.tsv");
   NaN : constant Real := Real (Number ("nan"));
   Inf : constant Real := Real (Number ("inf"));
   type Values is array (Positive range <>) of Real;

   function Split (S : String) return Values is
      V : Values (1 .. 6001);
      N : Natural := 0;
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
               V : constant Values := Split (To_String (R (3)));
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
      A : constant Values := Split (To_String (R (4)));
      Sys : constant Sdof := (A (1), A (2));
   begin
      if To_String (R (1)) = "free_response" then
         return Free.Free_Response (Sys, A (3), A (4), A (5));
      end if;
      declare
         N : constant Natural := Natural (A (6));
         P : constant Central.Load_Array := Load (To_String (R (5)), N);
         Short : constant Boolean := To_String (R (3)) = "short_out";
         Out_Rows : Central.History (1 .. N - Boolean'Pos (Short));
         Status : constant Central.Step_Result :=
           Central.Central_Difference (Sys, A (3), P, [A (4), A (5)], Out_Rows);
         Index : constant Natural := Natural'Value (To_String (R (6)));
      begin
         if not Status.Ok then
            return (Ok => False, Failure => Status.Failure);
         end if;
         return (Ok => True, Value => Out_Rows (Index / 3 + 1));
      end;
   end Evaluate;

   --  Given each fixture row, when replayed, then O, X and errors pass.
   procedure Replay is
      Path : constant String :=
        (if Real'Machine_Mantissa = 24 then "cases_f32.tsv" else "cases.tsv");
      Data : constant Table := Read ("../tests/fixtures/" & Path);
      Free_Count, Central_Count, Errors : Natural := 0;
   begin
      for R of Data.Rows loop
         if To_String (R (1)) in "free_response" | "central_difference" then
            declare
               Result : constant Free.State_Result := Evaluate (R);
               Expected : constant String := To_String (R (7));
               Label_Text : constant String :=
                 To_String (R (1)) & " " & To_String (R (3)) & " " & To_String (R (6));
            begin
               if To_String (R (1)) = "free_response" then
                  Free_Count := Free_Count + 1;
               else
                  Central_Count := Central_Count + 1;
               end if;
               Assert (Result.Ok = (Expected = "-"), Label_Text & " result kind");
               if not Result.Ok then
                  Errors := Errors + 1;
                  Assert
                    ((if Result.Failure.Kind = Unstable then "Unstable"
                      else "InvalidInput:" & Names.To_String (Result.Failure.Name))
                     = Expected, Label_Text & " error");
               else
                  declare
                     J : constant Positive :=
                       Natural'Value (To_String (R (6))) mod 3 + 1;
                     Y : constant Long_Float := Long_Float (Result.Value (J));
                     O : constant Long_Float := Number (To_String (R (8)));
                     Scale : constant Long_Float := Number (To_String (R (9)));
                     K : constant Long_Float := Number (To_String (R (10)));
                  begin
                     Assert (Fixture_Replay.Route_O
                       (Y, O, Scale, K, Long_Float (Epsilon)), Label_Text & " O");
                     if To_String (R (11)) /= "-" then
                        Assert (Fixture_Replay.Route_X
                          (Y, Number (To_String (R (11))), O, Scale, K,
                           Long_Float (Epsilon)), Label_Text & " X");
                     end if;
                  end;
               end if;
            end;
         end if;
      end loop;
      Assert (Free_Count = 605 and Central_Count = 129 and Errors = 8, "row counts");
   end Replay;

   --  Given an undamped state, when evolved, then energy stays constant.
   procedure Free_Properties is
      Times : constant Values := [0.1, 1.0, 7.5, 40.0];
      E0 : constant Real := 0.5 * 2.0**2 + 0.5 * 9.0 * Real (0.4)**2;
      Tol : constant Real := 512.0 * Epsilon;
   begin
      for Time of Times loop
         declare
            R : constant Free.State_Result :=
              Free.Free_Response ((3.0, 0.0), 0.4, 2.0, Time);
            U : constant Real := R.Value (1);
            V : constant Real := R.Value (2);
         begin
            Assert (abs (0.5 * V * V + 0.5 * 9.0 * U * U - E0) < Tol * E0, "energy");
            Assert (abs (R.Value (3) + 9.0 * U) < Tol, "equilibrium");
         end;
      end loop;
      declare
         Mid : constant Free.State_Result := Free.Free_Response ((2.0, 1.0), 1.0, -0.5, 1.3);
         Offset : constant Real := Real (1.0E-9);
         Lo : constant Free.State_Result :=
           Free.Free_Response ((2.0, 1.0 - Offset), 1.0, -0.5, 1.3);
         Hi : constant Free.State_Result :=
           Free.Free_Response ((2.0, 1.0 + Offset), 1.0, -0.5, 1.3);
         Z : constant Free.State_Result := Free.Free_Response ((3.0, 1.0), 2.0, 0.0, 0.0);
      begin
         for J in Mid.Value'Range loop
            Assert (abs (Lo.Value (J) - Mid.Value (J)) < Real (1.0E-8) + Tol
              and abs (Hi.Value (J) - Mid.Value (J)) < Real (1.0E-8) + Tol, "critical");
         end loop;
         Assert (Z.Value = Free.State'[2.0, 0.0, -18.0], "critical at zero");
      end;
   end Free_Properties;
begin
   Replay;
   Free_Properties;
end Dynamics_Tests;
