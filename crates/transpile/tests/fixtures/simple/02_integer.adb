with Ada.Text_IO; use Ada.Text_IO;
-- Integer arithmetic: add, sub, mul, div

procedure Integer_Test is
   A : Integer := 10;
   -- Declare integer variables
   B : Integer := 3;
begin
   Put_Line ("add:" & Integer'Image (A + B));
   -- Mixed operations with Integer type
   Put_Line ("sub:" & Integer'Image (A - B));
   Put_Line ("mul:" & Integer'Image (A * B));
   Put_Line ("div:" & Integer'Image (A / B));
end Integer_Test;
