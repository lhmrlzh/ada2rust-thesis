-- Ada95 运算符综合测试
procedure Operators_Comprehensive is
   A : Integer;
   B : Integer;
   C : Boolean;
   S : String;
begin
   -- 算术运算符
   A := 1 + 2;
   A := 5 - 3;
   A := 2 * 3;
   A := 10 / 2;
   A := 10 mod 3;
   A := 10 rem 3;
   A := 2 ** 3;
   
   -- 关系运算符
   C := A = B;
   C := A /= B;
   C := A < B;
   C := A <= B;
   C := A > B;
   C := A >= B;
   
   -- 逻辑运算符
   C := True and False;
   C := True or False;
   C := not True;
   C := True xor False;
   
   -- 短路逻辑运算符
   C := True and then False;
   C := True or else False;
   
   -- 字符串连接
   S := "Hello" & " " & "World";
   
   -- 成员测试
   C := A in 1 .. 10;
   C := A not in 1 .. 10;
   
   -- 箭头运算符（用于命名参数）
   null;
end Operators_Comprehensive;
