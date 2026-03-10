-- Ada95 分隔符和特殊符号综合测试

procedure Delimiters_Comprehensive is
   A : Integer;
   B : Integer;
   C : Character;
begin
   -- 括号
   A := (1 + 2) * 3;

   -- 点和冒号等号
   A := Integer'First;
   --  A := A := 5;

   -- 箭头和双点
   if A in 1 .. 10 then
      A := 5;
   end if;

   -- 其他符号：分号、逗号、冒号、竖线
   A := 1;
   B := 2;

   -- 双星和..
   A := 2 ** 3;

   -- 点点
   --  A := 1..10;

   -- 左移和右移（如果支持）
   --  A := A << 2;
   --  A := A >> 2;

   null;
end Delimiters_Comprehensive;
