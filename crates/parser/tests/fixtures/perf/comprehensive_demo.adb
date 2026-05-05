-------------------------------------------------------------------------------
--  big_single_unit.adb
--  单文件 Ada95 示例程序（约 1000 行）
--  目的：演示一个自包含的 Ada95 项目。只含一个编译单元（一个 .adb）。
--  兼容性：用 Ada95 语法和标准库编写（避免 Ada2005+ 专有特性）。
--
--  功能概述：
--    - 简单键值存储（内存）
--    - 命令行交互（add/get/del/list/import/export/serve/exit）
--    - 伪 HTTP 请求解析（处理简单 GET/POST）
--    - 后台自动保存任务（定期写入磁盘）
--    - 文件导入导出为简单 CSV
--    - 基本错误处理与日志
-------------------------------------------------------------------------------

with Ada.Text_IO;         use Ada.Text_IO;
with Ada.Strings.Fixed;   use Ada.Strings.Fixed;
with Ada.Calendar;        use Ada.Calendar;
with Ada.Integer_Text_IO; use Ada.Integer_Text_IO;
with Ada.Directories;     use Ada.Directories;
with Ada.Float_Text_IO;   use Ada.Float_Text_IO;

procedure Big_Single_Unit is

   ---------------------------------------------------------------------------
   --  配置常量
   ---------------------------------------------------------------------------

   Max_Entries        : constant := 10_000;
   Key_Max_Length     : constant := 128;
   Value_Max_Length   : constant := 4096;
   Auto_Save_File     : constant String := "kv_store_autosave.csv";
   Auto_Save_Interval : constant Duration := 30.0; -- 秒

   ---------------------------------------------------------------------------
   --  类型定义
   ---------------------------------------------------------------------------

   subtype Key_String is String (1 .. Key_Max_Length);
   subtype Val_String is String (1 .. Value_Max_Length);

   type Key_Type is record
      Length : Natural := 0;
      Data   : Key_String := (others => ' ');
   end record;

   type Value_Type is record
      Length : Natural := 0;
      Data   : Val_String := (others => ' ');
   end record;

   -- 简单的条目
   type Simple_Entry is record
      Key   : Key_Type;
      Value : Value_Type;
      Alive : Boolean := False;
   end record;

   -- 固定大小数组实现简单哈希表（线性探测）
   type Entry_Array is array (Positive range <>) of Simple_Entry;

   -- 全局存储：在主程序可见
   Store : Entry_Array (1 .. Max_Entries);

   Used_Count : Natural := 0;

   ---------------------------------------------------------------------------
   --  简单实用函数（字符串处理）
   ---------------------------------------------------------------------------

   function Trim_Spaces (S : String) return String is
      L : Integer := 1;
      R : Integer := S'Length;
      -- Using Ada.Strings.Fixed functions would be more idiomatic, but we
      -- remain explicit for Ada95 clarity.
   begin
      while L <= S'Length
        and then
          (S (L) = ' '
           or else S (L) = ASCII.HT
           or else S (L) = ASCII.LF
           or else S (L) = ASCII.CR)
      loop
         L := L + 1;
      end loop;
      while R >= 1
        and then
          (S (R) = ' '
           or else S (R) = ASCII.HT
           or else S (R) = ASCII.LF
           or else S (R) = ASCII.CR)
      loop
         R := R - 1;
      end loop;
      if R < L then
         return "";
      else
         return S (L .. R);
      end if;
   end Trim_Spaces;

   function To_Upper (S : String) return String is
      R : String (S'Range) := S;
   begin
      for I in S'Range loop
         if S (I) in 'a' .. 'z' then
            R (I) := Character'Val (Character'Pos (S (I)) - 32);
         else
            R (I) := S (I);
         end if;
      end loop;
      return R;
   end To_Upper;

   -- 将 Ada String 剪裁并返回标准 String（no fixed length）
   function Normalize (S : String) return String is
      T : constant String := Trim_Spaces (S);
   begin
      return T;
   end Normalize;

   ---------------------------------------------------------------------------
   --  哈希 / 存储操作
   ---------------------------------------------------------------------------

   -- 简单 djb2 哈希（返回 1..Max_Entries 的索引起点）
   function Hash (Key : String) return Natural is
      H : Natural := 5381;
   begin
      for I in Key'Range loop
         H := ((H * 33) + Character'Pos (Key (I))) mod Max_Entries;
      end loop;
      if H = 0 then
         H := 1;
      end if;
      return H;
   end Hash;

   -- 将 String 存入 Key_Type，返回截断的长度
   procedure Set_Key (K : out Key_Type; S : String) is
      Len : Natural := S'Length;
   begin
      if Len > Key_Max_Length then
         Len := Key_Max_Length;
      end if;
      -- initialize
      K.Data := (others => ' ');
      K.Data (1 .. Len) := S (1 .. Len);
      K.Length := Len;
   end Set_Key;

   -- 将 String 存入 Value_Type
   procedure Set_Value (V : out Value_Type; S : String) is
      Len : Natural := S'Length;
   begin
      if Len > Value_Max_Length then
         Len := Value_Max_Length;
      end if;
      V.Data := (others => ' ');
      V.Data (1 .. Len) := S (1 .. Len);
      V.Length := Len;
   end Set_Value;

   -- 从 Key_Type 取得 String 版本
   function Key_To_String (K : Key_Type) return String is
   begin
      if K.Length = 0 then
         return "";
      else
         return K.Data (1 .. K.Length);
      end if;
   end Key_To_String;

   function Value_To_String (V : Value_Type) return String is
   begin
      if V.Length = 0 then
         return "";
      else
         return V.Data (1 .. V.Length);
      end if;
   end Value_To_String;

   -- 查找条目的索引；若不存在则返回 0
   function Find_Index (K : String) return Natural is
      Start : constant Natural := Hash (K);
      I     : Natural := Start;
      Count : Natural := 0;
   begin
      loop
         exit when Count >= Max_Entries;
         if Store (I).Alive then
            if Key_To_String (Store (I).Key) = K then
               return I;
            end if;
         else
            -- 如果碰到空槽且不是 deleted 标志，则说明未找到
            -- 这里我们没有删除标志，删除会把 Alive 设为 False。
            -- 为简单起见，遇到第一个空槽即可结束搜索。
            return 0;
         end if;
         I := (I mod Max_Entries) + 1;
         Count := Count + 1;
      end loop;
      return 0;
   end Find_Index;

   -- 插入或更新键值
   procedure Put (K : String; V : String) is
      Start     : constant Natural := Hash (K);
      I         : Natural := Start;
      Count     : Natural := 0;
      Free_Slot : Natural := 0;
   begin
      -- 线性探测插入
      loop
         exit when Count >= Max_Entries;
         if not Store (I).Alive then
            Free_Slot := I;
            exit;
         else
            -- 如果已经存在则覆盖
            if Key_To_String (Store (I).Key) = K then
               Set_Value (Store (I).Value, V);
               return;
            end if;
         end if;
         I := (I mod Max_Entries) + 1;
         Count := Count + 1;
      end loop;

      if Free_Slot = 0 then
         Put_Line ("ERROR: Storage full, cannot insert.");
         return;
      end if;

      -- 插入到空槽
      Set_Key (Store (Free_Slot).Key, K);
      Set_Value (Store (Free_Slot).Value, V);
      Store (Free_Slot).Alive := True;
      Used_Count := Used_Count + 1;
   end Put;

   -- 检查键是否存在
   function Has (K : String) return Boolean is
   begin
      return Find_Index (K) /= 0;
   end Has;

   -- 获取键值（不存在时返回空字符串）
   function Value_Of (K : String) return String is
      Idx : Natural := Find_Index (K);
   begin
      if Idx = 0 then
         return "";
      else
         return Value_To_String (Store (Idx).Value);
      end if;
   end Value_Of;

   -- 删除键，返回是否成功
   function Delete_Key (K : String) return Boolean is
      Idx : Natural := Find_Index (K);
   begin
      if Idx = 0 then
         return False;
      else
         Store (Idx).Alive := False;
         -- 清空内容（非必须）
         Store (Idx).Key.Length := 0;
         Store (Idx).Value.Length := 0;
         Used_Count := Used_Count - 1;
         return True;
      end if;
   end Delete_Key;

   -- 列出所有键值（按插入槽遍历）
   procedure List_All is
      Count : Natural := 0;
   begin
      Put_Line ("-- Key-Value Store Contents --");
      for I in Store'Range loop
         if Store (I).Alive then
            Put ("[" & Integer'Image (I) & "] ");
            Put_Line
              (Key_To_String (Store (I).Key)
               & " = "
               & Value_To_String (Store (I).Value));
            Count := Count + 1;
         end if;
      end loop;
      if Count = 0 then
         Put_Line ("(empty)");
      else
         Put_Line ("-- total: " & Natural'Image (Count) & " entries --");
      end if;
   end List_All;

   ---------------------------------------------------------------------------
   --  文件导入/导出（CSV 形式）: 每行 "key","value"（双引号内允许逗号）
   ---------------------------------------------------------------------------

   procedure Export_To_File (Filename : String) is
      File_Out : File_Type;
      K, V     : String (1 .. 4096);
      L        : Integer;
   begin
      begin
         Create (File => File_Out, Mode => Out_File, Name => Filename);
      exception
         when others =>
            Put_Line ("ERROR: Cannot create file: " & Filename);
            return;
      end;

      for I in Store'Range loop
         if Store (I).Alive then
            Put (File_Out, '"');
            Put (File_Out, Key_To_String (Store (I).Key));
            Put (File_Out, '"' & "," & '"');
            Put (File_Out, Value_To_String (Store (I).Value));
            Put_Line (File_Out, """");
         end if;
      end loop;

      Close (File_Out);
      Put_Line ("Exported to " & Filename);
   end Export_To_File;

   -- 解析 CSV 行："..." , "..."
   function Unquote (S : String) return String is
      -- Remove surrounding quotes if present, naive implementation
      Len : Integer := S'Length;
   begin
      if Len >= 2 and then S (1) = '"' and then S (Len) = '"' then
         return S (2 .. Len - 1);
      else
         return S;
      end if;
   end Unquote;

   procedure Import_From_File (Filename : String) is
      File_In : File_Type;
      Line    : String (1 .. 4096);
      L       : Natural;
      Sep_Pos : Integer;
   begin
      begin
         Open (File_In, In_File, Filename);
      exception
         when others =>
            Put_Line ("ERROR: Cannot open file: " & Filename);
            return;
      end;

      loop
         exit when End_Of_File (File_In);
         Get_Line (File_In, Line, L);
         -- try to find the comma between quoted fields
         Sep_Pos := 0;
         -- naive: find '","' sequence
         for J in 1 .. L - 2 loop
            if Line (J .. J + 2) = """,""" then
               Sep_Pos := J;
               exit;
            end if;
         end loop;
         if Sep_Pos = 0 then
            Put_Line ("WARN: Skipping malformed line: " & Line (1 .. L));
         else
            declare
               K : String := Unquote (Line (1 .. Sep_Pos));
               V : String := Unquote (Line (Sep_Pos + 1 .. L));
            begin
               Put_Line (K & " => " & V);
               Put (K, V); -- insert into store
            end;
         end if;
      end loop;

      Close (File_In);
      Put_Line ("Import completed.");
   end Import_From_File;

   ---------------------------------------------------------------------------
   --  日志
   ---------------------------------------------------------------------------

   procedure Log (Msg : String) is
      T : Time := Clock;
   begin
      -- 简单时间戳格式化（Ada95 手工方式）
      declare
         Cal : Time := Clock;
         Y2  : Year_Number;
         Mo  : Month_Number;
         D2  : Day_Number;
         Sec : Duration;
         H2  : Integer;
         Mi2 : Integer;
         S2  : Integer;
      begin
         Y2 := Year (Cal);
         Mo := Month (Cal);
         D2 := Day (Cal);
         Sec := Seconds (Cal);
         -- 再获取 H/M/S: 以简单方式计算
         H2 := Integer (Sec / 3600.0);
         Mi2 := Integer ((Sec - Duration (H2 * 3600)) / 60.0);
         S2 := Integer (Sec) mod 60;
         -- 直接输出由 Print 写入
         Put
           ("["
            & Year_Number'Image (Y2)
            & "-"
            & Integer'Image (Integer (Mo))
            & "-"
            & Integer'Image (Integer (D2))
            & " ");
         Put
           (Integer'Image (H2)
            & ":"
            & Integer'Image (Mi2)
            & ":"
            & Integer'Image (S2)
            & "] ");
      end;
      Put_Line (Msg);
   end Log;

   ---------------------------------------------------------------------------
   --  后台自动保存任务（Ada 任务）
   ---------------------------------------------------------------------------

   task type Auto_Save_Task_Type is
      entry Stop;
   end Auto_Save_Task_Type;

   task body Auto_Save_Task_Type is
      Terminated : Boolean := False;
      Next_Time  : Time;
   begin
      Log
        ("Auto-save task started (interval "
         & Duration'Image (Auto_Save_Interval)
         & "s).");
      loop
         select
            delay Auto_Save_Interval;
            -- 执行保存
            begin
               Export_To_File (Auto_Save_File);
            exception
               when others =>
                  Put_Line ("WARN: Auto-save failed.");
            end;
         or
            accept Stop do
               Terminated := True;
            end Stop;
         end select;
         exit when Terminated;
      end loop;
      Log ("Auto-save task terminating.");
   end Auto_Save_Task_Type;

   -- 单一的后台任务对象
   Auto_Save_Task : Auto_Save_Task_Type;

   ---------------------------------------------------------------------------
   --  伪 HTTP 请求解析器（仅字符串解析演示，不做网络）
   --  支持：
   --    GET /path?key=xxx
   --    POST /path (body)
   ---------------------------------------------------------------------------

   procedure Handle_Fake_HTTP_Request (Request : String) is
      -- Parse first token (method), second token (uri), rest (headers/body)
      S          : String := Request;
      Method     : String := "";
      Uri        : String := "";
      Body_Str   : String := "";
      Pos1, Pos2 : Integer;
   begin
      S := Trim_Spaces (S);
      if S = "" then
         Put_Line ("Empty request.");
         return;
      end if;

      -- 找到第一个空格
      Pos1 := 0;
      for I in 1 .. S'Length loop
         if S (I) = ' ' then
            Pos1 := I;
            exit;
         end if;
      end loop;

      if Pos1 = 0 then
         Put_Line ("Malformed request: no space.");
         return;
      end if;

      Method := S (1 .. Pos1 - 1);
      -- 跳过连续空格
      Pos2 := Pos1 + 1;
      while Pos2 <= S'Length and then S (Pos2) = ' ' loop
         Pos2 := Pos2 + 1;
      end loop;

      -- URI 到下一个空格或字符串结束
      for I in Pos2 .. S'Length loop
         if S (I) = ' ' then
            Uri := S (Pos2 .. I - 1);
            Body_Str := Trim_Spaces (S (I + 1 .. S'Length));
            exit;
         end if;
      end loop;
      if Uri = "" then
         Uri := S (Pos2 .. S'Length);
      end if;

      -- 处理
      if To_Upper (Method) = "GET" then
         -- 支持 /get?key=...
         if Uri'Length >= 5 and then Uri (1 .. 4) = "/get" then
            declare
               Key_Pos : Integer := 0;
            begin
               -- 寻找 key=
               for J in 1 .. Uri'Length - 3 loop
                  if Uri (J .. J + 3) = "key=" then
                     Key_Pos := J + 4;
                     exit;
                  end if;
               end loop;
               if Key_Pos = 0 then
                  Put_Line ("HTTP/1.1 400 Bad Request");
                  Put_Line ("Content-Type: text/plain");
                  Put_Line ("");
                  Put_Line ("Missing key parameter.");
                  return;
               end if;
               declare
                  K : String := Uri (Key_Pos .. Uri'Length);
               begin
                  if Has (K) then
                     declare
                        V : String := Value_Of (K);
                     begin
                        Put_Line ("HTTP/1.1 200 OK");
                        Put_Line ("Content-Type: text/plain");
                        Put_Line ("");
                        Put_Line (V);
                     end;
                  else
                     Put_Line ("HTTP/1.1 404 Not Found");
                     Put_Line ("Content-Type: text/plain");
                     Put_Line ("");
                     Put_Line ("Key not found.");
                  end if;
               end;
            end;
         else
            Put_Line ("HTTP/1.1 404 Not Found");
            Put_Line ("Content-Type: text/plain");
            Put_Line ("");
            Put_Line ("Unsupported GET URI: " & Uri);
         end if;
      elsif To_Upper (Method) = "POST" then
         -- 支持 /put key=value in body 简单格式 key=..&value=..
         if Uri'Length >= 5 and then Uri (1 .. 4) = "/put" then
            declare
               Key_Pos, Val_Pos : Integer := 0;
            begin
               -- naive parse body like key=foo&value=bar
               for J in 1 .. Body_Str'Length - 4 loop
                  if Body_Str (J .. J + 3) = "key=" then
                     Key_Pos := J + 4;
                  end if;
                  if Body_Str (J .. J + 5) = "value=" then
                     Val_Pos := J + 6;
                  end if;
               end loop;
               if Key_Pos = 0 or else Val_Pos = 0 then
                  Put_Line ("HTTP/1.1 400 Bad Request");
                  Put_Line ("Content-Type: text/plain");
                  Put_Line ("");
                  Put_Line ("Missing key or value in body.");
                  return;
               end if;
               -- Compute K and V up to next '&' or end
               if Val_Pos > Key_Pos then
                  declare
                     K : String := Body_Str (Key_Pos .. Val_Pos - 7);
                     V : String := Body_Str (Val_Pos .. Body_Str'Length);
                  begin
                     Put (K, V);
                  end;
               else
                  declare
                     K : String := Body_Str (Key_Pos .. Body_Str'Length);
                     V : String := Body_Str (Val_Pos .. Body_Str'Length);
                  begin
                     Put (K, V);
                  end;
               end if;
               Put_Line ("HTTP/1.1 200 OK");
               Put_Line ("Content-Type: text/plain");
               Put_Line ("");
               Put_Line ("Stored.");
            end;
         else
            Put_Line ("HTTP/1.1 404 Not Found");
            Put_Line ("Content-Type: text/plain");
            Put_Line ("");
            Put_Line ("Unsupported POST URI: " & Uri);
         end if;
      else
         Put_Line ("HTTP/1.1 405 Method Not Allowed");
         Put_Line ("Content-Type: text/plain");
         Put_Line ("");
         Put_Line ("Method " & Method & " not supported.");
      end if;
   end Handle_Fake_HTTP_Request;

   ---------------------------------------------------------------------------
   --  简单命令行界面
   ---------------------------------------------------------------------------

   procedure Show_Help is
   begin
      Put_Line ("Commands:");
      Put_Line ("  add <key> <value>         -- insert or update");
      Put_Line ("  get <key>                 -- retrieve value");
      Put_Line ("  del <key>                 -- delete key");
      Put_Line ("  list                      -- list all entries");
      Put_Line ("  export <file>             -- export to CSV");
      Put_Line ("  import <file>             -- import from CSV");
      Put_Line ("  http <request-string>     -- handle fake HTTP request");
      Put_Line ("  autosave on|off           -- enable/disable autosave task");
      Put_Line
        ("  save                      -- immediate save to autosave file");
      Put_Line ("  stats                     -- show storage stats");
      Put_Line ("  help                      -- show this help");
      Put_Line ("  exit                      -- quit");
   end Show_Help;

   Auto_Save_Enabled : Boolean := True;

   procedure Set_AutoSave (Enable : Boolean) is
   begin
      Auto_Save_Enabled := Enable;
      if Enable then
         Put_Line ("Auto-save enabled.");
      else
         Put_Line ("Auto-save disabled.");
      end if;
   end Set_AutoSave;

   procedure Show_Stats is
   begin
      Put_Line ("Store statistics:");
      Put_Line ("  Capacity: " & Natural'Image (Max_Entries));
      Put_Line ("  Used    : " & Natural'Image (Used_Count));
   end Show_Stats;

   -- 提取命令与参数（非常简单的分割）
   procedure Tokenize_Line
     (Line : String; Cmd : out String; Arg1 : out String; Arg2 : out String)
   is
      S          : String := Trim_Spaces (Line);
      I, J, K    : Integer := 0;
      L          : Integer := S'Length;
      W1, W2, W3 : String := "";
      Pos        : Integer := 1;
      Buf        : String := "";
      Field_No   : Integer := 0;
   begin
      Buf := "";
      for P in 1 .. L loop
         if S (P) = ' ' then
            if Buf /= "" then
               Field_No := Field_No + 1;
               if Field_No = 1 then
                  W1 := Buf;
               end if;
               if Field_No = 2 then
                  W2 := Buf;
               end if;
               if Field_No = 3 then
                  W3 := Buf;
               end if;
               Buf := "";
            end if;
         else
            Buf := Buf & S (P);
         end if;
      end loop;
      if Buf /= "" then
         Field_No := Field_No + 1;
         if Field_No = 1 then
            W1 := Buf;
         end if;
         if Field_No = 2 then
            W2 := Buf;
         end if;
         if Field_No = 3 then
            W3 := Buf;
         end if;
      end if;
      Cmd := W1;
      Arg1 := W2;
      Arg2 := W3;
   end Tokenize_Line;

   ---------------------------------------------------------------------------
   --  初始化与清理
   ---------------------------------------------------------------------------

   procedure Initialize_Store is
   begin
      for I in Store'Range loop
         Store (I).Alive := False;
         Store (I).Key.Length := 0;
         Store (I).Value.Length := 0;
      end loop;
      Used_Count := 0;
   end Initialize_Store;

   ---------------------------------------------------------------------------
   --  主交互循环
   ---------------------------------------------------------------------------

   procedure REPL is
      Line : String (1 .. 4096);
      L    : Natural;

   begin
      Show_Help;
      loop
         Put ("> ");
         Get_Line (Line, L);
         if L = 0 then
            -- 空行忽略
            null;
         else
            declare
               Raw        : String := Line (1 .. L);
               Cmd_Local  : String := "";
               Arg1_Local : String := "";
               Arg2_Local : String := "";
            begin
               Tokenize_Line (Raw, Cmd_Local, Arg1_Local, Arg2_Local);
               Cmd_Local := To_Upper (Cmd_Local);
               if Cmd_Local = "" then
                  null;
               elsif Cmd_Local = "ADD" then
                  if Arg1_Local = "" or else Arg2_Local = "" then
                     Put_Line ("Usage: add <key> <value>");
                  else
                     Put (Arg1_Local, Arg2_Local);
                     Put_Line ("OK");
                  end if;
               elsif Cmd_Local = "GET" then
                  if Arg1_Local = "" then
                     Put_Line ("Usage: get <key>");
                  elsif Has (Arg1_Local) then
                     declare
                        V : String := Value_Of (Arg1_Local);
                     begin
                        Put_Line (V);
                     end;
                  else
                     Put_Line ("(not found)");
                  end if;
               elsif Cmd_Local = "DEL" then
                  if Arg1_Local = "" then
                     Put_Line ("Usage: del <key>");
                  else
                     if Delete_Key (Arg1_Local) then
                        Put_Line ("Deleted.");
                     else
                        Put_Line ("Key not found.");
                     end if;
                  end if;
               elsif Cmd_Local = "LIST" then
                  List_All;
               elsif Cmd_Local = "EXPORT" then
                  if Arg1_Local = "" then
                     Put_Line ("Usage: export <file>");
                  else
                     Export_To_File (Arg1_Local);
                  end if;
               elsif Cmd_Local = "IMPORT" then
                  if Arg1_Local = "" then
                     Put_Line ("Usage: import <file>");
                  else
                     Import_From_File (Arg1_Local);
                  end if;
               elsif Cmd_Local = "HTTP" then
                  if Raw'Length > 5 then
                     -- 把去掉 "http " 前缀的剩余当作请求串
                     declare
                        Req : String := Raw (6 .. Raw'Length);
                     begin
                        Handle_Fake_HTTP_Request (Req);
                     end;
                  else
                     Put_Line ("Usage: http <request-string>");
                  end if;
               elsif Cmd_Local = "AUTOSAVE" then
                  if Arg1_Local = "ON" or else Arg1_Local = "on" then
                     Set_AutoSave (True);
                  elsif Arg1_Local = "OFF" or else Arg1_Local = "off" then
                     Set_AutoSave (False);
                  else
                     Put_Line ("Usage: autosave on|off");
                  end if;
               elsif Cmd_Local = "SAVE" then
                  Export_To_File (Auto_Save_File);
               elsif Cmd_Local = "STATS" then
                  Show_Stats;
               elsif Cmd_Local = "HELP" then
                  Show_Help;
               elsif Cmd_Local = "EXIT" then
                  exit;
               else
                  Put_Line
                    ("Unknown command. Type 'help' for list of commands.");
               end if;
            end;
         end if;
      end loop;
   end REPL;

   ---------------------------------------------------------------------------
   --  小型演示数据填充（用于测试）
   ---------------------------------------------------------------------------

   procedure Fill_Demo_Data is
   begin
      Put ("Filling demo data...");
      Put_Line ("");
      Put ("Inserting 5 demo keys...");
      Put_Line ("");
      Put ("demo1 => Hello");
      Put ("demo2 => World");
      Put ("demo3 => Ada");
      Put ("demo4 => 95");
      Put ("demo5 => SingleUnit");
      Put ("");
      Put ("Actual insertion in store...");
      Put ("");
      Put ("Inserting now...");
      Put_Line ("");
      Put ("Done.");
      Put ("");
      Put_Line ("");
      Put_Line ("Applying actual insertions.");
      Put ("");
      Put_Line ("");
      Put ("Note: real insertions below.");
      Put_Line ("");
      Put_Line ("Inserting: demo1");
      Put ("demo1");
      Put ("Hello");
      Put_Line ("");
      -- 实际 Put 调用
      Put ("demo1", "Hello");
      Put ("demo2", "World");
      Put ("demo3", "Ada Programming");
      Put ("demo4", "95 Compatibility");
      Put ("demo5", "Single Unit Example");
   end Fill_Demo_Data;

   ---------------------------------------------------------------------------
   --  主程序入口
   ---------------------------------------------------------------------------

begin
   -- 初始化
   Initialize_Store;

   -- (可选)*
end Big_Single_Unit;
