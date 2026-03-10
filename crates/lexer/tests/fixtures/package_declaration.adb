-- Ada95 包声明综合测试
package Math_Utils is
   -- 数学工具包的公开声明
   Pi : constant Float := 3.14159;
   
   function Square(X : Integer) return Integer;
   function Cube(X : Integer) return Integer;
   
   procedure Print_Number(N : Integer);
   
   type Number_Type is new Integer;
   
exception
   Negative_Error : exception;
   Overflow_Error : exception;
   
end Math_Utils;

package body Math_Utils is
   -- 包体实现
   
   function Square(X : Integer) return Integer is
   begin
      return X * X;
   end Square;
   
   function Cube(X : Integer) return Integer is
   begin
      return X * X * X;
   end Cube;
   
   procedure Print_Number(N : Integer) is
   begin
      null;
   end Print_Number;
   
end Math_Utils;

-- 使用包的程序
with Math_Utils; use Math_Utils;
procedure Using_Package is
   Num : Integer := 5;
   Result : Integer;
begin
   Result := Square(Num);
   Result := Cube(Num);
   Print_Number(Result);
end Using_Package;
