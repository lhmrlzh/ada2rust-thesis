with Ada.Text_IO; use Ada.Text_IO;
-- For loop: iterate range and accumulate sum

procedure Loop_Test is
   Sum : Integer := 0;
begin
   -- For loop over integer range 1..5
   for I in 1 .. 5 loop
      Sum := Sum + I;
      -- Accumulate sum in loop body
   end loop;
   Put_Line ("sum=" & Integer'Image (Sum));
end Loop_Test;
