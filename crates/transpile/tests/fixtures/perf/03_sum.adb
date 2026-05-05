with Ada.Text_IO; use Ada.Text_IO;
-- Sum of squares: N=20000, mod 1_000_000_007 to avoid overflow
procedure SeriesSum_Bench is
   N : constant Integer := 20000;
   M : constant Integer := 1_000_000_007;
   Total : Integer := 0;
   I : Integer;
begin
   I := 1;
   while I <= N loop
      Total := (Total + (I * I mod M)) mod M;
      I := I + 1;
   end loop;
   Put_Line(Integer'Image(Total));
end SeriesSum_Bench;
