with Ada.Text_IO; use Ada.Text_IO;
-- Test 2D array: initialization, indexing, element access
procedure Array2D_Test is
   -- 2x3 matrix with literal initialization
   type Matrix is array (1..2, 1..3) of Integer;
   M : Matrix := ((1,2,3), (4,5,6));
   -- Access element at row 2, column 2
begin
   Put_Line("m22=" & Integer'Image(M(2,2)));
end Array2D_Test;
