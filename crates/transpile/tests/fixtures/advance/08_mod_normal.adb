with Ada.Text_IO; use Ada.Text_IO;
-- Optimization 3: Normal
-- mod 100, inner_type u8 → standard modulo (v % 100)
-- 12000 iterations of modular arithmetic

procedure ModNormal_Bench is
   -- Non-power-of-two modulus: standard modulo
   type Mod100 is mod 100;
   Acc, X : Mod100;
   I : Integer := 0;
begin
   -- Modular multiply-accumulate with 100 modulus
   Acc := 1;
   X := 1;
   while I < 12000 loop
      Acc := Acc * X + Acc + X;
      X := X + Acc;
      I := I + 1;
   end loop;
   Put_Line(Integer'Image(Integer(Acc)));
end ModNormal_Bench;
