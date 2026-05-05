-- Ada95 边界情况测试
procedure Edge_Cases is
   -- 数字与标识符相邻
   A123 : Integer := 123;
   
   -- 空格处理
   B : Integer := 1   +   2;
   
   -- 多个符号相邻
   C : Boolean := (True) and (False);
   
   -- 长数字
   BigNum : constant Integer := 999_999_999_999;
   
   -- 空字符串
   EmptyStr : constant String := "";
   
   -- 字符串内的特殊字符
   SpecialStr : constant String := "Special chars: !@#$%^&*()";
   
   -- 数字后的点（属性引用，不是小数点）
   LastVal : constant Integer := Integer'Last;
   
   -- 连续的运算符
   D : Integer := 1 + (- 2);  -- 一元负号
   
   -- 范围表达式
   subtype SmallInt is Integer range 1 .. 100;
   
   -- 属性在属性后面
   -- Result : Integer := MyType'Base'Size;  -- 链式属性
   
begin
   null;
end Edge_Cases;
