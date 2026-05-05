with Ada.Text_IO; use Ada.Text_IO;
-- Scalar computation stress test: GCD + LCM + factorial
-- Scalar computation stress test: GCD + LCM + factorial chain

procedure Compute_Test is
   A, B, Tmp, Gcd, Lcm, Fact : Integer;
   I : Integer;
begin
   -- Euclidean algorithm for GCD
   A := 48;
   B := 18;

   -- Euclidean GCD
   -- LCM via GCD relation
   while B /= 0 loop
      Tmp := B;
      B := A mod B;
      A := Tmp;
   -- Factorial computation
   end loop;
   Gcd := A;

   -- LCM via GCD
   A := 48;
   B := 18;
   Lcm := (A * B) / Gcd;

   -- Factorial
   Fact := 1;
   I := 1;
   while I <= 10 loop
      Fact := Fact * I;
      I := I + 1;
   end loop;

   Put_Line(Integer'Image(Gcd));
   Put_Line(Integer'Image(Lcm));
   Put_Line(Integer'Image(Fact));
end Compute_Test;
