procedure Expressions_Test is
   A : Integer := 10;
   B : Integer := 20;
   C : Integer;
   D : Boolean;
begin
   -- Arithmetic expressions
   C := A + B;
   C := A - B;
   C := A * B;
   C := A / B;
   C := A mod B;
   C := A rem B;
   C := A ** 2;
   C := -A;
   C := abs A;

   -- Logical
   D := (A > B) and (B > 0);
   D := (A > B) or (B > 0);
   D := (A > B) xor (B > 0);
   D := (A > 0) and then (B > 0);
   D := (A > 0) or else (B < 0);

   -- Relational
   D := A = B;
   D := A /= B;
   D := A < B;
   D := A <= B;
   D := A > B;
   D := A >= B;

   -- Membership
   D := A in 1 .. 100;
   D := A not in 1 .. 100;

   -- Qualified expression
   C := Integer'(A + B);

   -- Allocator
   declare
      type Int_Ptr is access Integer;
      P : Int_Ptr;
   begin
      P := new Integer'(42);
   end;

   -- Function call in expression
   declare
      function Square (X : Integer) return Integer is
      begin
         return X * X;
      end Square;
      R : Integer;
   begin
      R := Square (5);
   end;

   -- String concatenation
   declare
      S : String (1 .. 10);
      T : String (1 .. 5);
   begin
      S := T & "World";
   end;

end Expressions_Test;
