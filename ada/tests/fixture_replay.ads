pragma Ada_2022;

with Interfaces;

--  The comparison rules of tests/common (replay), as functions (test code).
--  Route O: |y - o| <= k * eps * scale and y is not a NaN.
--  Route X: |y - x| <= k * eps * scale + |x - o|.
--  Bounds use Rust greater-than rejection, including nonfinite differences.
--  A libm port is compared by its bits.

package Fixture_Replay
  with SPARK_Mode => Off  --  IEEE nonfinite values in fixture tests
is

   function Bits (X : Long_Float) return Interfaces.Unsigned_64;

   function Bits32 (X : Float) return Interfaces.Unsigned_32;

   --  Equal bits; two NaN values count as equal.
   function Same_Bits (A, B : Long_Float) return Boolean;

   function Same_Bits32 (A, B : Float) return Boolean;

   function Route_O (Y, O, Scale, K, Eps : Long_Float) return Boolean;

   function Route_X (Y, X, O, Scale, K, Eps : Long_Float) return Boolean;

end Fixture_Replay;
