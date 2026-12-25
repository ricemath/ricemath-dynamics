with Interfaces;
with Ricemath_Dynamics.Free;
with Ricemath_Dynamics.Newmark;
with Ricemath_Dynamics.Piecewise;

package body Ricemath_Dynamics.Spectrum
  with SPARK_Mode => Off  --  float arithmetic over sampled records
is
   package Motion is new Ricemath_Dynamics.Free;
   package Steps is new Ricemath_Dynamics.Piecewise;
   package Plastic is new Ricemath_Dynamics.Newmark;

   function Bad (Name, Reason : String) return Status
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Check_Dt (Dt : Real) return Status
   is (if Is_Finite (Dt) and then Dt > Zero
       then (Ok => True)
       else Bad ("dt", "must be finite and greater than 0"));

   function Check_Zeta (Name : String; Zeta : Real) return Status
   is (if Is_Finite (Zeta) and then Zeta >= Zero
       then (Ok => True)
       else Bad (Name, "must be finite and not negative"));

   function Check_Ag (Ag : Load_Array) return Status is
   begin
      if Ag'Length = 0 then
         return Bad ("ag", "must not be empty");
      end if;
      for V of Ag loop
         if not Is_Finite (V) then
            return Bad ("ag", "must be finite");
         end if;
      end loop;
      return (Ok => True);
   end Check_Ag;

   function Check_Periods (Periods : Load_Array) return Status is
   begin
      if Periods'Length = 0 then
         return Bad ("periods", "must not be empty");
      end if;
      for V of Periods loop
         if not (Is_Finite (V) and then V > Zero) then
            return Bad ("periods", "must be finite and greater than 0");
         end if;
      end loop;
      return (Ok => True);
   end Check_Periods;

   --  The checks that both functions make first, in the Rust order.
   function Check_Common
     (Ag : Load_Array; Dt, Zeta : Real; Periods : Load_Array) return Status
   is
      S : Status := Check_Ag (Ag);
   begin
      if S.Ok then
         S := Check_Dt (Dt);
      end if;
      if S.Ok then
         S := Check_Zeta ("zeta", Zeta);
      end if;
      return (if S.Ok then Check_Periods (Periods) else S);
   end Check_Common;

   --  Sdof::from_period: period, zeta, then omega = 2 pi / period.
   function From_Period (Period, Zeta : Real) return Sdof_Result is
      Omega : constant Real := Tau / Period;
   begin
      if not (Is_Finite (Period) and then Period > Zero) then
         return
           (Ok      => False,
            Failure =>
              Invalid ("period", "must be finite and greater than 0"));
      end if;
      declare
         S : constant Status := Check_Zeta ("zeta", Zeta);
      begin
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         elsif not (Is_Finite (Omega) and then Omega > Zero) then
            return
              (Ok      => False,
               Failure =>
                 Invalid ("omega", "must be finite and greater than 0"));
         elsif Omega < Min_Positive then
            return
              (Ok      => False,
               Failure => Invalid ("omega", "must not be subnormal"));
         end if;
         return (Ok => True, Value => (Omega => Omega, Zeta => Zeta));
      end;
   end From_Period;

   function Response_Spectrum
     (Ag       : Load_Array;
      Dt, Zeta : Real;
      Periods  : Load_Array;
      Out_Rows : in out Row3_Array) return Status
   is
      S : constant Status := Check_Common (Ag, Dt, Zeta, Periods);
      J : Integer := Out_Rows'First;
   begin
      if not S.Ok then
         return S;
      elsif Out_Rows'Length < Periods'Length then
         return Bad ("out", "must have at least one row per period");
      end if;
      for Period of Periods loop
         declare
            Sys : constant Sdof_Result := From_Period (Period, Zeta);
         begin
            if not Sys.Ok then
               return (Ok => False, Failure => Sys.Failure);
            end if;
            declare
               Peak : constant Steps.Peak_Result :=
                 Steps.Piecewise_Peak (Sys.Value, Dt, Steps.Load_Array (Ag));
               W    : constant Real := Sys.Value.Omega;
            begin
               if not Peak.Ok then
                  return (Ok => False, Failure => Peak.Failure);
               end if;
               Out_Rows (J) :=
                 [Peak.Value, W * Peak.Value, W * (W * Peak.Value)];
               J := J + 1;
            end;
         end;
      end loop;
      return (Ok => True);
   end Response_Spectrum;

   --  One exact step of the total-motion state (u, v) over Dt.
   procedure Advance
     (U, V : in out Real; Prev, Ground, Dt, Zeta, Omega, EC, ES : Real)
   is
      W2  : constant Real := Omega * Omega;
      Dp  : constant Real := -Ground + Prev;
      Up0 : constant Real :=
        -Prev / W2 - Two * (Zeta * Omega) * Dp / (Dt * W2 * W2);
      Vp  : constant Real := Dp / (Dt * W2);
      X0  : constant Real := U - Up0;
      Y0  : constant Real := V - Vp;
      Un  : constant Real :=
        Up0 + Dp / W2 + (EC * X0 + ES * (Y0 + Zeta * Omega * X0));
      Vn  : constant Real :=
        Vp + (EC * Y0 - ES * (Zeta * Omega * Y0 + W2 * X0));
   begin
      U := Un;
      V := Vn;
   end Advance;

   --  Peaks [SV, SA] of one system over the whole record; fills Work.
   function Total_Peaks
     (Sys : Sdof; Ag : Load_Array; Dt : Real; Work : in out Row3_Array)
      return Row2
   is
      Omega        : constant Real := Sys.Omega;
      W2           : constant Real := Omega * Omega;
      Damping      : constant Real := Two * Sys.Zeta * Omega;
      EC, ES       : Real;
      U, V, SV, SA : Real := Zero;
      Prev         : Real := Ag (Ag'First);
      Acc          : Real;
      J            : Integer := Work'First;
   begin
      Motion.Transition (Sys, Dt, EC, ES);
      for I in Ag'Range loop
         if I > Ag'First then
            Advance (U, V, Prev, Ag (I), Dt, Sys.Zeta, Omega, EC, ES);
         end if;
         Acc := -Ag (I) - Damping * V - W2 * U;
         Work (J) := [U, V, Acc];
         SV := Max (SV, Abs_Value (V));
         SA := Max (SA, Abs_Value (Acc + Ag (I)));
         Prev := Ag (I);
         J := J + 1;
      end loop;
      return [SV, SA];
   end Total_Peaks;

   function Response_Spectrum_Total
     (Ag       : Load_Array;
      Dt, Zeta : Real;
      Periods  : Load_Array;
      Work     : in out Row3_Array;
      Out_Rows : in out Row2_Array) return Status
   is
      S : constant Status := Check_Common (Ag, Dt, Zeta, Periods);
      J : Integer := Out_Rows'First;
   begin
      if not S.Ok then
         return S;
      elsif Work'Length < Ag'Length then
         return Bad ("work", "must have at least one row per sample");
      elsif Out_Rows'Length < Periods'Length then
         return Bad ("out", "must have at least one row per period");
      end if;
      for Period of Periods loop
         declare
            Sys : constant Sdof_Result := From_Period (Period, Zeta);
         begin
            if not Sys.Ok then
               return (Ok => False, Failure => Sys.Failure);
            end if;
            Out_Rows (J) := Total_Peaks (Sys.Value, Ag, Dt, Work);
            J := J + 1;
         end;
      end loop;
      return (Ok => True);
   end Response_Spectrum_Total;

   function Failed (E : Error) return Real_Result
   is (Ok => False, Failure => E);

   function Check_Hardening (H : Real) return Status
   is (if not Is_Finite (H)
       then Bad ("hardening", "must be finite")
       elsif H < Zero or else H > One
       then Bad ("hardening", "must be in [0, 1]")
       else (Ok => True));

   function Check_Mu (Mu : Real) return Status
   is (if not Is_Finite (Mu)
       then Bad ("mu", "must be finite")
       elsif Mu < One
       then Bad ("mu", "must be at least 1")
       else (Ok => True));

   --  check_ductility of the Rust crate: hardening, dt, ag, work.
   function Check_Ductility
     (H, Dt : Real; Ag : Load_Array; Work : Row4_Array) return Status
   is
      S : Status := Check_Hardening (H);
   begin
      if S.Ok then
         S := Check_Dt (Dt);
      end if;
      if S.Ok then
         S := Check_Ag (Ag);
      end if;
      if S.Ok and then Work'Length < Ag'Length then
         S := Bad ("work", "must have one row per sample");
      end if;
      return S;
   end Check_Ductility;

   function Ductility_Demand
     (Sys                        : Sdof;
      Yield_Force, Hardening, Dt : Real;
      Ag                         : Load_Array;
      Work                       : in out Row4_Array) return Real_Result
   is
      S    : Status :=
        (if Is_Finite (Yield_Force) and then Yield_Force > Zero
         then (Ok => True)
         else Bad ("yield_force", "must be finite and greater than 0"));
      Peak : Real := Zero;
   begin
      if S.Ok then
         S := Check_Ductility (Hardening, Dt, Ag, Work);
      end if;
      if S.Ok then
         S :=
           Plastic.Newmark_Bilinear
             (Sys, Yield_Force, Hardening, Dt, Plastic.Load_Array (Ag), Work);
      end if;
      if not S.Ok then
         return Failed (S.Failure);
      end if;
      for I in Work'First .. Work'First + Ag'Length - 1 loop
         Peak := Max (Peak, Abs_Value (Work (I) (1)));
      end loop;
      return
        (Ok => True, Value => Peak / (Yield_Force / (Sys.Omega * Sys.Omega)));
   end Ductility_Demand;

   function Yield_Strength_For_Ductility
     (Sys               : Sdof;
      Mu, Hardening, Dt : Real;
      Ag                : Load_Array;
      Work              : in out Row4_Array) return Real_Result
   is
      S : Status := Check_Mu (Mu);
   begin
      if S.Ok then
         S := Check_Ductility (Hardening, Dt, Ag, Work);
      end if;
      if not S.Ok then
         return Failed (S.Failure);
      end if;
      declare
         F0_R : constant Real_Result :=
           Ductility_Demand (Sys, One, One, Dt, Ag, Work);
         F0   : Real;
         High : Real;
         Low  : Real;
         Mid  : Real;
         D    : Real_Result;
      begin
         if not F0_R.Ok then
            return F0_R;
         end if;
         F0 := F0_R.Value;
         if F0 <= Zero or else not Is_Finite (F0) then
            return Failed ((Kind => Not_Converged, Sweeps => 0));
         elsif Mu = One then
            return (Ok => True, Value => F0);
         end if;
         High := F0;
         for J in 1 .. 199 loop
            Low :=
              F0
              * (One
                 - From_U32 (Interfaces.Unsigned_32 (J)) / From_F64 (200.0));
            D := Ductility_Demand (Sys, Low, Hardening, Dt, Ag, Work);
            if not D.Ok then
               return D;
            elsif D.Value >= Mu then
               for K in 1 .. 60 loop
                  exit when High - Low <= From_F64 (4.0) * Epsilon * F0;
                  Mid := Low + (High - Low) * Half;
                  D := Ductility_Demand (Sys, Mid, Hardening, Dt, Ag, Work);
                  if not D.Ok then
                     return D;
                  elsif D.Value >= Mu then
                     Low := Mid;
                  else
                     High := Mid;
                  end if;
               end loop;
               return (Ok => True, Value => Low + (High - Low) * Half);
            end if;
            High := Low;
         end loop;
         return Failed ((Kind => Not_Converged, Sweeps => 199));
      end;
   end Yield_Strength_For_Ductility;

   function Constant_Ductility_Spectrum
     (Ag           : Load_Array;
      Dt, Zeta, Mu : Real;
      Hardening    : Real;
      Periods      : Load_Array;
      Work         : in out Row4_Array;
      Out_Rows     : in out Row3_Array) return Status
   is
      S : Status := Check_Ag (Ag);
      J : Integer := Out_Rows'First;
   begin
      if S.Ok then
         S := Check_Dt (Dt);
      end if;
      if S.Ok then
         S := Check_Zeta ("zeta", Zeta);
      end if;
      if S.Ok then
         S := Check_Mu (Mu);
      end if;
      if S.Ok then
         S := Check_Hardening (Hardening);
      end if;
      if S.Ok then
         S := Check_Periods (Periods);
      end if;
      if S.Ok and then Work'Length < Ag'Length then
         S := Bad ("work", "must have one row per sample");
      end if;
      if S.Ok and then Out_Rows'Length < Periods'Length then
         S := Bad ("out", "must have one row per period");
      end if;
      if not S.Ok then
         return S;
      end if;
      for Period of Periods loop
         declare
            Sys : constant Sdof_Result := From_Period (Period, Zeta);
         begin
            if not Sys.Ok then
               return (Ok => False, Failure => Sys.Failure);
            end if;
            declare
               FY : constant Real_Result :=
                 Yield_Strength_For_Ductility
                   (Sys.Value, Mu, Hardening, Dt, Ag, Work);
            begin
               if not FY.Ok then
                  return (Ok => False, Failure => FY.Failure);
               end if;
               declare
                  F0 : constant Real_Result :=
                    Ductility_Demand (Sys.Value, One, One, Dt, Ag, Work);
               begin
                  if not F0.Ok then
                     return (Ok => False, Failure => F0.Failure);
                  end if;
                  Out_Rows (J) :=
                    [FY.Value,
                     FY.Value / (Sys.Value.Omega * Sys.Value.Omega),
                     F0.Value / FY.Value];
               end;
            end;
            J := J + 1;
         end;
      end loop;
      return (Ok => True);
   end Constant_Ductility_Spectrum;
end Ricemath_Dynamics.Spectrum;
