with Ada.Text_IO; use Ada.Text_IO;
procedure Modular_Test is
   type Byte is mod 256;
   X : Byte := 200;
   Y : Byte := 100;
begin
   X := X + Y;
   Put_Line("sum=" & Integer'Image(Integer(X)));
end Modular_Test;
