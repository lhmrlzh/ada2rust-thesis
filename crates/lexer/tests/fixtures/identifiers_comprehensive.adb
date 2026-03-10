-- Ada95 标识符综合测试
procedure Identifiers_Comprehensive is
   -- 简单标识符
   Simple : Integer;
   
   -- 带下划线的标识符
   With_Underscore : Integer;
   Multiple_Under_Scores : Integer;
   
   -- 大小写混合
   CamelCase : Integer;
   UPPERCASE : Integer;
   lowercase : Integer;
   
   -- 数字在中间
   Name123 : Integer;
   Test_456_Name : Integer;
   
   -- 长标识符
   VeryLongIdentifierNameWithManyCharactersThatIsStillValid : Integer;
   
   -- UTF-8 字符标识符 (Ada2005+ 支持，但 Ada95 可能不支持)
   -- NameWithUTF8Ñ : Integer;
   
   -- 保留字不能作为标识符
   -- if : Integer;  -- 错误
   -- procedure : Integer;  -- 错误
   
begin
   Simple := 1;
   With_Underscore := 2;
   CamelCase := 3;
   UPPERCASE := 4;
   lowercase := 5;
   Name123 := 6;
   Test_456_Name := 7;
   VeryLongIdentifierNameWithManyCharactersThatIsStillValid := 8;
   
   null;
end Identifiers_Comprehensive;
