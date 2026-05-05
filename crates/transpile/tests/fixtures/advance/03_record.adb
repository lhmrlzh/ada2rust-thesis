with Ada.Text_IO; use Ada.Text_IO;
-- Test simple record type: fields, initialization, field access
procedure Record_Test is
   -- 2D point with X,Y integer coordinates
   type Point is record
      X, Y : Integer;
   end record;
   P : Point;
begin
   -- Access uninitialized field (default 0)
   Put_Line("x=" & Integer'Image(P.X));
   -- Modify record fields via selected component
   P.X := 3;
   P.Y := 4;
   -- Verify updated values
   Put_Line("x=" & Integer'Image(P.X));
   Put_Line("y=" & Integer'Image(P.Y));
end Record_Test;
