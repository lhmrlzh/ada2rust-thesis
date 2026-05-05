with Ada.Text_IO; use Ada.Text_IO;
-- Modular fast exponentiation benchmark (all 3 optimizations)
-- Tests ** (pow) with fast exponentiation algorithm

procedure ModPow_Bench is
   type Byte is mod 256;     -- WrapAround (256 = u8::MAX+1)
   type Mod128 is mod 128;   -- PowerOfTwo (128 = 2^7)
   type Mod100 is mod 100;   -- Normal (non-power-of-two)

   A : Byte := 3;
   B : Mod128 := 3;
   C : Mod100 := 3;
begin
   A := A ** 4;   -- 3^4 = 81 mod 256 = 81, WrapAround
   B := B ** 4;   -- 3^4 = 81 mod 128 = 81, PowerOfTwo
   C := C ** 4;   -- 3^4 = 81 mod 100 = 81, Normal
   Put_Line(Integer'Image(Integer(A)));
   Put_Line(Integer'Image(Integer(B)));
   Put_Line(Integer'Image(Integer(C)));
end ModPow_Bench;
