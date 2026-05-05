with Ada.Text_IO; use Ada.Text_IO;
-- GCD + LCM for all pairs 1..N, N=200, tests mod + nested loops
procedure GcdLcm_Bench is
   N : constant Integer := 200;
   Total : Integer := 0;
   A, B, T, Gcd, Lcm : Integer;
begin
   A := 1;
   while A <= N loop
      B := 1;
      while B <= N loop
         -- Euclidean GCD
         T := A; Gcd := B;
         while Gcd /= 0 loop
            T := T mod Gcd;
            -- swap T, Gcd
            Lcm := T; T := Gcd; Gcd := Lcm;
         end loop;
         Gcd := T;
         Lcm := (A * B) / Gcd;
         Total := Total + Lcm;
         B := B + 1;
      end loop;
      A := A + 1;
   end loop;
   Put_Line(Integer'Image(Total mod 1000000));
end GcdLcm_Bench;
