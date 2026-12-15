with Ricemath_Dynamics.Free;

package body Ricemath_Dynamics.Piecewise
  with SPARK_Mode => Off  --  exact time-step float arithmetic
is
   package Motion is new Ricemath_Dynamics.Free;
   type Step is record
      EC, ES, S, W2, Dt : Real;
   end record;
   function Make_Step (Sys : Sdof; Dt : Real) return Step is
      EC, ES : Real;
   begin
      Motion.Transition (Sys, Dt, EC, ES);
      return (EC, ES, Sys.Zeta * Sys.Omega, Sys.Omega * Sys.Omega, Dt);
   end Make_Step;
   procedure Advance (C : Step; Prev, Next : Real; U, V : in out Real) is
      DP  : constant Real := Next - Prev;
      UP0 : constant Real :=
        Prev / C.W2 - Two * C.S * DP / (C.Dt * C.W2 * C.W2);
      VP  : constant Real := DP / (C.Dt * C.W2);
      X0  : constant Real := U - UP0;
      Y0  : constant Real := V - VP;
   begin
      U := UP0 + DP / C.W2 + (C.EC * X0 + C.ES * (Y0 + C.S * X0));
      V := VP + (C.EC * Y0 - C.ES * (C.S * Y0 + C.W2 * X0));
   end Advance;
   function Check_Load (Dt : Real; P : Load_Array) return Status is
   begin
      if not Is_Finite (Dt) or else Dt <= Zero then
         return
           (Ok      => False,
            Failure => Invalid ("dt", "must be finite and greater than 0"));
      elsif P'Length = 0 then
         return (Ok => False, Failure => Invalid ("p", "must not be empty"));
      end if;
      for V of P loop
         if not Is_Finite (V) then
            return (Ok => False, Failure => Invalid ("p", "must be finite"));
         end if;
      end loop;
      return (Ok => True);
   end Check_Load;
   function Piecewise_Exact
     (Sys      : Sdof;
      Dt       : Real;
      P        : Load_Array;
      Init     : Initial_State;
      Out_Rows : in out History) return Status
   is
      Checked : constant Status := Check_Load (Dt, P);
   begin
      if not Checked.Ok then
         return Checked;
      elsif not Is_Finite (Init (1)) then
         return (Ok => False, Failure => Invalid ("u0", "must be finite"));
      elsif not Is_Finite (Init (2)) then
         return (Ok => False, Failure => Invalid ("v0", "must be finite"));
      elsif Out_Rows'Length < P'Length then
         return
           (Ok      => False,
            Failure =>
              Invalid ("out", "must have at least one row per sample"));
      end if;
      declare
         C    : constant Step := Make_Step (Sys, Dt);
         U    : Real := Init (1);
         V    : Real := Init (2);
         Prev : Real := P (P'First);
         Slot : Integer := Out_Rows'First;
      begin
         for I in P'Range loop
            if I /= P'First then
               Advance (C, Prev, P (I), U, V);
               Slot := Slot + 1;
            end if;
            Out_Rows (Slot) := [U, V, P (I) - Two * C.S * V - C.W2 * U];
            Prev := P (I);
         end loop;
      end;
      return (Ok => True);
   end Piecewise_Exact;
   function Piecewise_Peak
     (Sys : Sdof; Dt : Real; P : Load_Array) return Peak_Result
   is
      Checked : constant Status := Check_Load (Dt, P);
   begin
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      end if;
      declare
         C          : constant Step := Make_Step (Sys, Dt);
         U, V, Peak : Real := Zero;
         Prev       : Real := P (P'First);
      begin
         for I in P'Range loop
            if I /= P'First then
               Advance (C, Prev, P (I), U, V);
               Peak := Max (Peak, abs U);
            end if;
            Prev := P (I);
         end loop;
         return (Ok => True, Value => Peak);
      end;
   end Piecewise_Peak;
end Ricemath_Dynamics.Piecewise;
