procedure Subprograms_Test is
   -- Simple procedure
   procedure Say_Hello is
   begin
      null;
   end Say_Hello;

   -- Procedure with parameters
   procedure Swap (A : in out Integer; B : in out Integer) is
      Tmp : Integer;
   begin
      Tmp := A;
      A := B;
      B := Tmp;
   end Swap;

   -- Function
   function Add (X, Y : Integer) return Integer is
   begin
      return X + Y;
   end Add;

   -- Function with default parameter
   function Multiply (X : Integer; Y : Integer := 1) return Integer is
   begin
      return X * Y;
   end Multiply;

   -- Procedure with named parameters
   procedure Increment (X : in out Integer; By : Integer := 1) is
   begin
      X := X + By;
   end Increment;

   -- Abstract subprogram (allowed in Ada95)
   -- Skipped: abstract subprograms require tagged types

begin
   Say_Hello;
end Subprograms_Test;
