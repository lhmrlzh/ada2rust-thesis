with Ada.Text_IO; use Ada.Text_IO;
-- Boolean logic: comparison and conditional output

procedure Boolean_Test is
   T : Boolean := True;
   F : Boolean := False;
   -- Boolean expression with and/or operators
begin
   if T and then not F then
      Put_Line ("bool OK");
   end if;
end Boolean_Test;
