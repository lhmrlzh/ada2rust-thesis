with Ada.Text_IO; use Ada.Text_IO;
-- Subtype declaration: constrained integer range

procedure Subtype_Test is
   -- Subtype Small_Int is range 1..10
   X : Integer := 5;
   Y : Integer := 10;
begin
   Y := Y + X;
   Put_Line ("sum=" & Integer'Image (Y));
end Subtype_Test;
