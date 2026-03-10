-- Ada95 属性引用综合测试
procedure Attributes_Comprehensive is
   type MyInt is range 1 .. 100;
   
   -- 类型属性
   First : Integer := MyInt'First;      -- 最小值
   Last : Integer := MyInt'Last;        -- 最大值
   Base : Integer := MyInt'Base;        -- 基类型
   Size : Integer := MyInt'Size;        -- 位大小
   
   -- 数组/字符串属性
   S : String := "Hello";
   Len : Integer := S'Length;           -- 长度
   Range_Attr : Integer := S'First;     -- 第一个索引
   
   -- 属性引用范围
   subtype SmallInt is Integer range 1 .. 50;
   R : Integer range SmallInt'Range;
   
   -- 其他属性示例
   Image : String := Integer'Image(42);  -- 转换为字符串
   
begin
   null;
end Attributes_Comprehensive;
