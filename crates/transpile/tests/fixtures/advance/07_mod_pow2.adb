with Ada.Text_IO; use Ada.Text_IO;
-- Optimization 2: PowerOfTwo
-- mod 128 = 2^7, inner_type u8 → bitwise AND (v & 127)
-- 15000 iterations of modular multiply-accumulate

procedure ModPow2_Bench is
   -- Power-of-two modulus: bitwise AND optimization
   type Mod128 is mod 128;
   Acc, X : Mod128;
   I : Integer := 0;
begin
   -- Modular multiply-accumulate with 128 modulus
   Acc := 1;
   X := 1;
   while I < 15000 loop
      Acc := Acc * X + Acc + X;
      X := X + Acc;
      I := I + 1;
   end loop;
   Put_Line(Integer'Image(Integer(Acc)));
end ModPow2_Bench;
