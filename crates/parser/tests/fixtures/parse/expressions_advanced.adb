procedure Expressions_Advanced_Test is
   type Int_Array is array (1 .. 10) of Integer;
   Arr : Int_Array;
   X : Integer;

   -- Type conversion
   type Meters is new Float;
   M : Meters;
   F : Float;

   -- Explicit dereference
   type Int_Ptr is access Integer;
   Ptr : Int_Ptr := new Integer'(42);
   X_Deref : Integer;
begin
   -- Slice
   Arr (2 .. 5) := (others => 0);

   -- Selected component
   X := Arr (1);

   -- Attribute reference
   X := Integer'Last;

   -- Range attribute
   declare
      subtype Small is Integer range 1 .. 10;
   begin
      null;
   end;

   -- Explicit dereference
   X_Deref := Ptr.all;

   -- Qualified expression with aggregate
   type Point is record
      X, Y : Integer;
   end record;
   P : Point := Point'(X => 1, Y => 2);

   -- Type conversion
   M := Meters (F);
   F := Float (M);

end Expressions_Advanced_Test;
