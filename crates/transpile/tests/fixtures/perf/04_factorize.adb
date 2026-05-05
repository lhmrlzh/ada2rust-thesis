with Ada.Text_IO; use Ada.Text_IO;
-- Prime factorization: factorize all numbers 2..500 using trial division
-- Output sum of largest prime factors as checksum

procedure Factorize_Bench is
   Total            : Integer := 0;
   N, D, Max_Factor : Integer;
   I                : Integer;
begin
   I := 2;
   while I <= 500 loop
      N := I;
      D := 2;
      Max_Factor := 1;
      while D * D <= N loop
         while N mod D = 0 loop
            Max_Factor := D;
            N := N / D;
         end loop;
         D := D + 1;
      end loop;
      if N > 1 then
         Max_Factor := N;
      end if;
      Total := Total + Max_Factor;
      I := I + 1;
   end loop;
   Put_Line (Integer'Image (Total));
end Factorize_Bench;
