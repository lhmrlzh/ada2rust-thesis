procedure Declarations_Test is
   -- Object declarations
   X : Integer := 42;
   Pi : constant Float := 3.14159;
   Name : constant String := "Ada95";

   -- Subtype declarations
   subtype Natural is Integer range 0 .. Integer'Last;
   subtype Small_Int is Integer range -100 .. 100;

   -- Enumeration type
   type Color is (Red, Green, Blue, 'A');  -- char literal in enum

   -- Integer types
   type Days is range 1 .. 31;

   -- Modular type
   type Byte is mod 256;

   -- Fixed point
   type Temperature is delta 0.1 range -273.15 .. 1000.0;

   -- Floating point
   type Voltage is digits 6 range -1_000_000.0 .. 1_000_000.0;

   -- Array types
   type Vector is array (1 .. 10) of Float;
   type Matrix is array (1 .. 3, 1 .. 3) of Float;

   -- Record type
   type Point is record
      X, Y : Integer;
   end record;

   -- Discriminant record
   type Buffer (Size : Integer) is record
      Data : String (1 .. Size);
   end record;

   -- Access types
   type Int_Ptr is access Integer;
   type Func_Ptr is access function (X : Integer) return Integer;

begin
   null;
end Declarations_Test;
