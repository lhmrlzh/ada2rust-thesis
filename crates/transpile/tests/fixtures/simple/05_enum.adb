with Ada.Text_IO; use Ada.Text_IO;
-- Enumeration type: declaration, assignment, case statement

procedure Enum_Test is
   -- Declare enumeration with three literals
   type Color is (Red, Green, Blue);
   C : Color := Red;
begin
   -- Assign enum literal to variable
   case C is
      when Red   =>
         -- Case dispatch on enum value
         Put_Line ("RED");

      when Green =>
         Put_Line ("GREEN");

      when Blue  =>
         Put_Line ("BLUE");
   end case;
end Enum_Test;
