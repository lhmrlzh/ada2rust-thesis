-- Ada95 记录类型综合测试
procedure Record_Types is
   
   -- 基础记录类型
   type Person_Record is record
      Name : String(1 .. 50);
      Age : Integer;
      Height : Float;
   end record;
   
   -- 嵌套记录类型
   type Address_Record is record
      Street : String(1 .. 100);
      City : String(1 .. 50);
      ZipCode : String(1 .. 10);
   end record;
   
   -- 包含另一个记录的记录
   type Employee_Record is record
      Person : Person_Record;
      Address : Address_Record;
      Salary : Float;
      ID : Integer;
   end record;
   
   -- 带有默认值的记录
   type Point_Record is record
      X : Float := 0.0;
      Y : Float := 0.0;
      Z : Float := 0.0;
   end record;
   
   -- 带有数组的记录
   type Data_Record is record
      Name : String(1 .. 30);
      Values : array (1 .. 10) of Integer;
      Count : Integer;
   end record;
   
   -- 变量声明
   Person : Person_Record;
   Employee : Employee_Record;
   Point : Point_Record;
   
   -- 带初始化的记录
   Origin : Point_Record := (X => 0.0, Y => 0.0, Z => 0.0);
   Location : Point_Record := (others => 0.0);
   
begin
   
   -- 字段访问
   Person.Age := 30;
   Person.Height := 1.75;
   
   -- 嵌套字段访问
   Employee.Person.Age := 25;
   Employee.Address.City := "Beijing";
   Employee.Salary := 50000.0;
   
   -- 点初始化
   Point.X := 1.0;
   Point.Y := 2.0;
   Point.Z := 3.0;
   
   -- 完整记录赋值
   Origin := (X => 10.0, Y => 20.0, Z => 30.0);
   
   -- 部分赋值
   Location := (X => 5.0, Y => 5.0, Z => others => 0.0);
   
   null;
   
end Record_Types;
