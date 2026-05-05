with Ada.Text_IO; use Ada.Text_IO;
-- Trial division prime count: N=5000, tests loops + mod + conditionals
procedure PrimeSieve_Bench is
   N : constant Integer := 5000;

   function Is_Prime(X : Integer) return Boolean is
      D : Integer;
   begin
      if X < 2 then return False; end if;
      D := 2;
      while D * D <= X loop
         if X mod D = 0 then return False; end if;
         D := D + 1;
      end loop;
      return True;
   end Is_Prime;

   Count : Integer := 0;
   I : Integer;
begin
   I := 2;
   while I <= N loop
      if Is_Prime(I) then Count := Count + 1; end if;
      I := I + 1;
   end loop;
   Put_Line(Integer'Image(Count));
end PrimeSieve_Bench;
