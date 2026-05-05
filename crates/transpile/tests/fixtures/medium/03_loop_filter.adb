with Ada.Text_IO; use Ada.Text_IO;
-- Loop with filter: count even numbers in range

procedure LoopFilter is
   Count : Integer := 0;
begin
   for I in 1 .. 20 loop
      -- For loop with conditional mod filter
      if I mod 2 = 0 then
         Count := Count + 1;
      end if;
   end loop;
   Put_Line ("even=" & Integer'Image (Count));
end LoopFilter;
