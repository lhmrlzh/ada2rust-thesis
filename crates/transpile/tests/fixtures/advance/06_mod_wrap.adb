with Ada.Text_IO; use Ada.Text_IO;
-- Optimization 1: WrapAround (mod 256 = u8::MAX+1 → natural wrapping)
-- Modular Fibonacci 20000 iterations
procedure ModWrap_Bench is
   type Byte is mod 256;
   A, B, X : Byte;
   -- 8-bit modular type with natural wrapping
   I : Integer := 0;
begin
   A := 1;
   B := 1;
   -- Modular Fibonacci: each step wraps naturally in u8
   -- Modular Fibonacci: addition wraps at 256
   while I < 20000 loop
      X := A + B;
      A := B;
      B := X;
      I := I + 1;
   end loop;
   Put_Line(Integer'Image(Integer(A)));
   Put_Line(Integer'Image(Integer(B)));
end ModWrap_Bench;
