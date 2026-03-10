-- Ada95 UTF-8 支持测试
-- 注释中的 UTF-8 字符：中文、日本語、한글、Ελληνικά
procedure UTF8_Support is
   -- UTF-8 字符在字符串中
   Message : constant String := "你好世界";  -- 中文
   Chinese_Greeting : constant String := "你好";
   Japanese_Hello : constant String := "こんにちは";
   Korean_Hello : constant String := "안녕하세요";
   Greek_Hello : constant String := "Γεια σας";
   
   -- UTF-8 字符在字符字面量中（单个字符）
   -- Char_CN : constant Character := '你';  -- 可能超过单个字符宽度
   
   -- 字符串连接中的 UTF-8
   Concatenated : constant String := "Hello " & "世界";
   
begin
   null;
end UTF8_Support;
