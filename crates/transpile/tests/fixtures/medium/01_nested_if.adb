with Ada.Text_IO; use Ada.Text_IO;
-- Nested if-elsif-else: multi-level conditional dispatch

procedure NestedIf is
   Score : Integer := 85;
   Grade : Integer;
   -- Assign test score
begin
   if Score >= 90 then
      Grade := 1;
   -- Multi-branch grade classification
   elsif Score >= 80 then
      Grade := 2;
   elsif Score >= 70 then
      Grade := 3;
   else
      Grade := 0;
   end if;
   Put_Line ("grade=" & Integer'Image (Grade));
end NestedIf;
