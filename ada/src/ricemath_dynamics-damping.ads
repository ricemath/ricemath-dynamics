pragma Ada_2022;

generic
package Ricemath_Dynamics.Damping with
    SPARK_Mode => Off  --  float arithmetic and math functions
is
   type Vector is array (Integer range <>) of Real;
   type Pair is array (Positive range 1 .. 2) of Real;

   type Real_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Pair_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Pair;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  a0 = 2*wi*wj*(zi*wj - zj*wi)/d, a1 = 2*(zj*wj - zi*wi)/d,
   --  d = (wj - wi)*(wj + wi). C = a0*M + a1*K. Units: omega in rad/time.
   --  Errors in order: omega_i, omega_j positive finite, omega_j /= omega_i,
   --  zeta_i, zeta_j finite and not negative.
   function Rayleigh_Coefficients
     (Omega_I, Omega_J, Zeta_I, Zeta_J : Real) return Pair_Result;

   --  zeta = a0/(2*omega) + a1*omega/2. Units: omega in rad/time.
   --  Errors in order: a0, a1 finite, omega positive finite.
   function Rayleigh_Ratio (A0, A1, Omega : Real) return Real_Result;

   --  delta = ln(u_first/u_last)/cycles, zeta = delta/hypot(2*pi, delta).
   --  Units: amplitudes in one length unit, zeta dimensionless.
   --  Errors in order: u_first, u_last positive finite, u_last <= u_first,
   --  cycles >= 1.
   function Zeta_From_Decay
     (U_First, U_Last : Real; Cycles : Natural) return Real_Result;

   --  zeta = sin(atan2((f2-f1)*(f2+f1), f1**2+f2**2)/2). Units: f1, f2 in
   --  one frequency unit. Errors in order: f1, f2 positive finite, f2 > f1.
   function Zeta_From_Half_Power (F1, F2 : Real) return Real_Result;

   --  C(i,j) = a0*M(i,j) + a1*K(i,j), row-major n by n arrays.
   --  Units: a0 in 1/time, a1 in time, M in mass, K in mass/time**2, C in mass/time.
   --  Errors in order: n (order), a0, a1, m, k (finite), c length.
   --  Slices too short give "slice is too short". No allocation.
   function Rayleigh_Damping_Matrix
     (A0, A1 : Real; M, K : Vector; N : Natural; C : in out Vector)
      return Status;

   --  C = sum_j (M phi_j)(2 zeta_j omega_j)(M phi_j)', made symmetric.
   --  Units: M in mass, phi in 1/sqrt(mass), C in mass/time, zeta dimensionless.
   --  omega2 = squared frequencies. Row-major arrays; phi has modes in rows.
   --  Errors in order: n, m, phi finite, omega2 positive, zeta not negative,
   --  work length, c length.
   function Modal_Damping_Matrix
     (M, Phi, Omega2, Zeta : Vector;
      N                    : Natural;
      Work                 : in out Vector;
      C                    : in out Vector) return Status;

   --  zeta_j = phi_j' C phi_j / (2 sqrt(omega2_j)).
   --  Units: C in mass/time, phi in 1/sqrt(mass), omega2 in 1/time**2, zeta a ratio.
   --  Errors in order: n, c, phi finite, omega2 positive, zeta length.
   function Modal_Damping_Ratios
     (C, Phi, Omega2 : Vector; N : Natural; Zeta : in out Vector)
      return Status;
end Ricemath_Dynamics.Damping;
