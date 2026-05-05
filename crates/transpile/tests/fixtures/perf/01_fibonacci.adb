with Ada.Text_IO; use Ada.Text_IO;
-- Modular Fibonacci: fib(500) using type mod 2^31 (PowerOfTwo optimization)
-- Avoids i32 overflow, tests modular arithmetic + PowerOfTwo speed
procedure Fibonacci_Bench is
   type FibMod is mod 2_147_483_648;  -- 2^31, PowerOfTwo
   N : constant Integer := 500;

   function Fib(K : Integer) return FibMod is
      A, B, T : FibMod;
      I : Integer;
   begin
      A := 0; B := 1; I := 1;
      while I <= K loop
         T := A + B;
         A := B;
         B := T;
         I := I + 1;
      end loop;
      return A;
   end Fib;
begin
   Put_Line(Integer'Image(Integer(Fib(N) mod 256)));
end Fibonacci_Bench;
