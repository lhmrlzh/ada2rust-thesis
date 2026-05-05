procedure Derived_Types_Test is
   -- Derived type (simple)
   type My_Int is new Integer;

   -- Incomplete type declaration
   type Cell_Ptr;

   -- Private type (tagged)
   type Shape is tagged private;

   -- Record extension (derived type with extension)
   type Point is record
      X, Y : Integer;
   end record;
   type Colored_Point is new Point with record
      Color : Integer;
   end record;

   -- Null record
   type Empty is null record;

   -- Variant record
   type Expr_Kind is (Add, Sub, Lit);
   type Expr (Kind : Expr_Kind := Lit) is record
      case Kind is
         when Add | Sub =>
            L, R : Integer;
         when Lit =>
            Value : Integer;
      end case;
   end record;

   -- Unconstrained array
   type Float_Vector is array (Integer range <>) of Float;

   -- Array with index constraint
   subtype Small_Vector is Float_Vector (1 .. 10);

   -- Discriminant constraint (named association)
   type Buffer (Size : Integer) is record
      Data : String (1 .. Size);
   end record;
   B : Buffer (Size => 1024);  -- named discriminant association

   -- Extension aggregate
   P : Point := (X => 1, Y => 2);
   CP : Colored_Point := (P with Color => 5);

   -- Access to procedure
   type Handler is access procedure (X : Integer);

   -- Delta constraint
   subtype Fine_Delta is Duration delta 0.001;

   -- Tagged type with abstract subprogram
   type Abstract_Shape is abstract tagged record
      Area : Float;
   end record;
   procedure Draw (S : Abstract_Shape) is abstract;

   -- Decimal fixed point
   type Money is delta 0.01 digits 10;

   -- Number declaration
   Answer : constant := 42;

   -- Digits constraint
   subtype Small_Float is Float digits 6;

   -- Access definition (access parameter)
   procedure Apply (Action : access procedure (X : Integer)) is
   begin
      Action (42);
   end Apply;

private
   type Shape is tagged record
      Area : Float;
   end record;
end Derived_Types_Test;
