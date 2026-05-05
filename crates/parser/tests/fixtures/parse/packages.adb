with Ada.Text_IO;
use Ada.Text_IO;

procedure Packages_Test is
   -- Package specification
   package Math_Utils is
      function Square (X : Integer) return Integer;
      Pi : constant Float := 3.14159;
   private
      Epsilon : constant Float := 0.0001;
   end Math_Utils;

   -- Package body
   package body Math_Utils is
      function Square (X : Integer) return Integer is
      begin
         return X * X;
      end Square;
   end Math_Utils;

   X : Integer;
begin
   X := Math_Utils.Square (5);
end Packages_Test;
