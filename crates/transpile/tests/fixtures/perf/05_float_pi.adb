with Ada.Text_IO; use Ada.Text_IO;
-- Leibniz series for π alternation, N=50000, tests Float arithmetic
procedure FloatPi_Bench is
   N : constant Integer := 50000;
   Sum : Float := 0.0;
   Sign : Float := 1.0;
   Denom : Float := 1.0;
   I : Integer;
begin
   I := 0;
   while I < N loop
      Sum := Sum + Sign / Denom;
      Sign := -Sign;
      Denom := Denom + 2.0;
      I := I + 1;
   end loop;
   Put_Line(Integer'Image(Integer(Sum * 400.0)));
end FloatPi_Bench;
