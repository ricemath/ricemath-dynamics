pragma Ada_2022;

generic
package Ricemath_Dynamics.Damping with
    SPARK_Mode => Off  --  float arithmetic and math functions
is
   type Vector is array (Integer range <>) of Real;
   subtype Pair is Ricemath_Dynamics.Pair;
   type Real_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Failure : Error;
      end case;
   end record;
   subtype Pair_Result is Ricemath_Dynamics.Pair_Result;
   subtype Status is Ricemath_Dynamics.Status;
   --  d=(wj-wi)*(wj+wi); a0=2*wi*wj*(zi*wj-zj*wi)/d; a1=2*(zj*wj-zi*wi)/d.
   --  Units: omega rad/time, a0 1/time, a1 time. Errors: positive finite
   --  omega_i, omega_j, distinct omega_j; finite nonnegative zeta_i, zeta_j.
   function Rayleigh_Coefficients
     (Omega_I, Omega_J, Zeta_I, Zeta_J : Real) return Pair_Result;
   --  zeta=a0/(2*omega)+a1*omega/2; omega rad/time, zeta dimensionless.
   --  Errors: finite a0, a1; positive finite omega, in that order.
   function Rayleigh_Ratio (A0, A1, Omega : Real) return Real_Result;
   --  delta=ln(u_first/u_last)/cycles; zeta=delta/hypot(2*pi,delta).
   --  Units: amplitudes in length. Errors: positive finite u_first, u_last;
   --  u_last <= u_first; cycles >= 1, in that order.
   function Zeta_From_Decay
     (U_First, U_Last : Real; Cycles : Natural) return Real_Result;
   --  zeta=sin(atan2((f2-f1)*(f2+f1),f1*f1+f2*f2)/2), dimensionless.
   --  Errors: positive finite f1, f2 in one frequency unit; f2 > f1.
   function Zeta_From_Half_Power (F1, F2 : Real) return Real_Result;
   --  C=a0*M+a1*K, row-major; M mass, K mass/time**2, C mass/time.
   --  Errors: valid n, finite a0, a1, m, k, sufficient c, in that order.
   function Rayleigh_Damping_Matrix
     (A0, A1 : Real; M, K : Vector; N : Natural; C : in out Vector)
      return Status;
   --  C=sum_j (M*phi_j)*(2*zeta_j*sqrt(omega2_j))*(M*phi_j)', symmetric.
   --  Units: M mass, phi 1/sqrt(mass), omega2 1/time**2, C mass/time.
   --  Errors: n, finite m, phi, positive omega2, nonnegative zeta, work, c.
   function Modal_Damping_Matrix
     (M, Phi, Omega2, Zeta : Vector;
      N                    : Natural;
      Work                 : in out Vector;
      C                    : in out Vector) return Status;
   --  zeta_j=phi_j'*C*phi_j/(2*sqrt(omega2_j)), dimensionless.
   --  Units: C mass/time, phi 1/sqrt(mass), omega2 1/time**2.
   --  Errors: valid n, finite c, phi, positive omega2, sufficient zeta.
   function Modal_Damping_Ratios
     (C, Phi, Omega2 : Vector; N : Natural; Zeta : in out Vector)
      return Status;
end Ricemath_Dynamics.Damping;
