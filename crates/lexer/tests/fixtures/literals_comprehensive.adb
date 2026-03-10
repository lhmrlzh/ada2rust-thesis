-- Ada95 字面量综合测试
procedure Literals_Comprehensive is
   -- 整数字面量：十进制、十六进制、八进制、二进制
   Dec1 : constant Integer := 123;
   Dec2 : constant Integer := 0;
   Dec3 : constant Integer := 999_999_999;  -- 下划线分隔符
   
   Hex1 : constant Integer := 16#ABCD#;
   Hex2 : constant Integer := 16#abcd#;
   Hex3 : constant Integer := 16#1F_FF#;
   
   Oct1 : constant Integer := 8#777#;
   Oct2 : constant Integer := 8#0#;
   
   Bin1 : constant Integer := 2#1010_1100#;
   Bin2 : constant Integer := 2#0#;
   
   -- 浮点字面量
   Float1 : constant Float := 3.14;
   Float2 : constant Float := 0.5;
   Float3 : constant Float := 1.0e10;
   Float4 : constant Float := 1.0E-5;
   Float5 : constant Float := 123e2;
   Float6 : constant Float := 1.0e+10;
   Float7 : constant Float := 1_000.5_000;
   
   -- 十六进制浮点数
   HexFloat1 : constant Float := 16#1.8#e10;
   HexFloat2 : constant Float := 16#F.F#e-2;
   
   -- 字符字面量
   Char1 : constant Character := 'A';
   Char2 : constant Character := ' ';
   Char4 : constant Character := 'ñ';  -- UTF-8 字符
   
   -- 字符串字面量
   Str1 : constant String := "Hello World";
   Str2 : constant String := "";  -- 空字符串
   Str3 : constant String := "Line 1" & "Line 2";
   Str4 : constant String := "Double "" quote";

begin
   null;
end Literals_Comprehensive;
