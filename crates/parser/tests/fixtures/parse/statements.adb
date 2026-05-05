procedure Statements_Test is
   X : Integer := 0;
   Y : Integer := 1;
begin
   -- Null statement
   null;

   -- Assignment
   X := 42;

   -- If statement
   if X > 0 then
      X := 1;
   elsif X < 0 then
      X := -1;
   else
      X := 0;
   end if;

   -- Case statement
   case X is
      when 0 => Y := 0;
      when 1 .. 10 => Y := 1;
      when others => Y := -1;
   end case;

   -- Loop statement
   loop
      X := X + 1;
      exit when X > 100;
   end loop;

   -- While loop
   while X < 200 loop
      X := X + 1;
   end loop;

   -- For loop
   for I in 1 .. 10 loop
      Y := Y + I;
   end loop;

   -- Block statement
   declare
      Z : Integer := 5;
   begin
      X := Z;
   end;

   -- Goto
   <<Retry>>
   if X < 0 then
      X := 0;
      goto Retry;
   end if;

   -- Return (valid in procedure body)
   return;
end Statements_Test;
