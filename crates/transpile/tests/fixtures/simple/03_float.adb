with Ada.Text_IO; use Ada.Text_IO;
-- Floating point: constant and output

procedure Float_Test is
   F : Float := 3.14;
begin
   Put_Line ("pi~=" & Float'Image (F));
end Float_Test;
