generic
package Ricemath_Dynamics.Newmark.Mdof_Support with
    SPARK_Mode => Off  --  matrix float arithmetic and square roots
is
   --  Internal building blocks for the MDOF integrator. Arrays are row-major.
   subtype Vector is Load_Array;
   --  Exact length and finite entries, in that order; units follow the input.
   --  Returns Invalid_Input with Name and the Rust reason text before writes.
   function Input_Check
     (Name : String; A : Vector; Length : Natural) return Status;
   --  A=L*L'; in-place lower Cholesky. L has square-root units of A.
   --  Requires N>0 and N*N entries. The upper triangle is unchanged.
   --  Returns Not_Positive_Definite at the first nonpositive or NaN pivot,
   --  with a zero-based column. Earlier factor columns may have been written.
   function Factor (A : in out Vector; N : Positive) return Status;
   --  L*y=x, L'*result=y; overwrites x. Units: original RHS / original A.
   --  Requires a successful Factor, N*N factor entries and N RHS entries.
   --  No error result. Array origins may differ. No allocation.
   procedure Solve (A : Vector; N : Positive; X : in out Vector);
end Ricemath_Dynamics.Newmark.Mdof_Support;
