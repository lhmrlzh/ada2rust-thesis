procedure Generics_Test is
   -- Generic package
   generic
      type Element is private;
   package Stack is
      procedure Push (X : Element);
      function Pop return Element;
   end Stack;

   package body Stack is
      S : Element;
      procedure Push (X : Element) is
      begin
         S := X;
      end Push;
      function Pop return Element is
      begin
         return S;
      end Pop;
   end Stack;

   -- Generic function
   generic
      type T is private;
      with function "<" (A, B : T) return Boolean is <>;
   function Max (A, B : T) return T;

   function Max (A, B : T) return T is
   begin
      if A < B then
         return B;
      else
         return A;
      end if;
   end Max;

   -- Instantiations
   package Int_Stack is new Stack (Integer);
   function Int_Max is new Max (Integer);

begin
   null;
end Generics_Test;
