procedure Generics_Advanced_Test is
   -- Formal object declaration
   generic
      Max : Integer := 100;
   package Bounded_Container is
      function Is_Full return Boolean;
   end Bounded_Container;

   package body Bounded_Container is
      function Is_Full return Boolean is
      begin
         return False;
      end Is_Full;
   end Bounded_Container;

   -- Formal derived type
   generic
      type Base is new Integer;
   package Derived_Handler is
      procedure Process (X : Base);
   end Derived_Handler;

   package body Derived_Handler is
      procedure Process (X : Base) is
      begin
         null;
      end Process;
   end Derived_Handler;

   -- Formal discrete type
   generic
      type Discrete_Type is (<>);
   package Discrete_Utils is
      function Next (X : Discrete_Type) return Discrete_Type;
   end Discrete_Utils;

   package body Discrete_Utils is
      function Next (X : Discrete_Type) return Discrete_Type is
      begin
         return X;
      end Next;
   end Discrete_Utils;

   -- Formal signed integer type
   generic
      type Int_Type is range <>;
   package Int_Handler is
      procedure Process (X : Int_Type);
   end Int_Handler;

   package body Int_Handler is
      procedure Process (X : Int_Type) is
      begin
         null;
      end Process;
   end Int_Handler;

   -- Formal modular type
   generic
      type Mod_Type is mod <>;
   package Mod_Handler is
      procedure Process (X : Mod_Type);
   end Mod_Handler;

   package body Mod_Handler is
      procedure Process (X : Mod_Type) is
      begin
         null;
      end Process;
   end Mod_Handler;

   -- Formal floating point type
   generic
      type Float_Type is digits <>;
   package Float_Handler is
      procedure Process (X : Float_Type);
   end Float_Handler;

   package body Float_Handler is
      procedure Process (X : Float_Type) is
      begin
         null;
      end Process;
   end Float_Handler;

   -- Formal decimal fixed point type
   generic
      type Decimal_Fixed is delta <> digits <>;
   package Decimal_Fixed_Handler is
      procedure Process (X : Decimal_Fixed);
   end Decimal_Fixed_Handler;

   package body Decimal_Fixed_Handler is
      procedure Process (X : Decimal_Fixed) is begin null; end Process;
   end Decimal_Fixed_Handler;

   -- Formal fixed point type
   generic
      type Fixed_Type is delta <>;
   package Fixed_Handler is
      procedure Process (X : Fixed_Type);
   end Fixed_Handler;

   package body Fixed_Handler is
      procedure Process (X : Fixed_Type) is
      begin
         null;
      end Process;
   end Fixed_Handler;

   -- Formal subprogram with default name
   generic
      type T is private;
      with function "<" (A, B : T) return Boolean is <>;
   function Generic_Min (A, B : T) return T;

   function Generic_Min (A, B : T) return T is
   begin
      if A < B then
         return A;
      else
         return B;
      end if;
   end Generic_Min;

   -- Formal package
   generic
      type Element is private;
   package Gen_Stack is
      procedure Push (X : Element);
      function Pop return Element;
   end Gen_Stack;

   package body Gen_Stack is
      S : Element;
      procedure Push (X : Element) is
      begin
         S := X;
      end Push;
      function Pop return Element is
      begin
         return S;
      end Pop;
   end Gen_Stack;

   generic
      with package Stack_Instance is new Gen_Stack (<>);
   procedure Stack_User;

   procedure Stack_User is
   begin
      null;
   end Stack_User;

   -- Procedure instantiation
   generic
      type T is private;
   procedure Gen_Swap (A, B : in out T);

   procedure Gen_Swap (A, B : in out T) is
      Tmp : T;
   begin
      Tmp := A; A := B; B := Tmp;
   end Gen_Swap;

   procedure Swap_Int is new Gen_Swap (Integer);

   -- Instantiations
   package Int_Container is new Bounded_Container (50);
   type Color is (Red, Green, Blue);
   package Color_Utils is new Discrete_Utils (Color);
   type Byte is new Integer range 0 .. 255;
   package Byte_Handler is new Derived_Handler (Byte);

begin
   null;
end Generics_Advanced_Test;
