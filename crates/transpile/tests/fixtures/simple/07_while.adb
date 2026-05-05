with Ada.Text_IO; use Ada.Text_IO;
-- While loop: conditional iteration with counter

procedure While_Test is
   N : Integer := 5;
begin
   -- While loop with decrementing counter
   while N > 0 loop
      N := N - 1;
   end loop;
   Put_Line ("done");
end While_Test;
