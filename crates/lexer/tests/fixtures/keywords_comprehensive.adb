-- Ada95 关键字综合测试 (保留字)
procedure Keywords_Comprehensive is
   I : Integer;
begin
   -- 声明相关关键字
   declare
      X : Integer := 1;
      Y : Integer;
      type MyInt is range 1 .. 10;
      subtype SmallInt is Integer range 1 .. 100;
   begin
      null;
   end;
   
   -- 控制流关键字
   loop
      if I > 5 then
         exit;
      elsif I = 3 then
         I := I + 1;
      else
         I := I + 1;
      end if;
   end loop;
   
   -- case 语句
   case I is
      when 1 | 2 =>
         I := 10;
      when 3 .. 5 =>
         I := 20;
      when others =>
         I := 0;
   end case;
   
   -- 异常处理
   begin
      null;
   exception
      when others =>
         null;
   end;
   
   -- 标签（如果支持）
   <<Start>>
   I := 1;
   goto Start;
   
   null;
end Keywords_Comprehensive;
