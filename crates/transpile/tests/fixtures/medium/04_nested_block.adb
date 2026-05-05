with Ada.Text_IO; use Ada.Text_IO;
-- Nested block: declare local variable in inner scope

procedure NestedBlock is
   X : Integer := 1;
   -- Inner declare block introduces local X
begin
   X := (X + 2) * 3;
   Put_Line ("x=" & Integer'Image (X));
end NestedBlock;
