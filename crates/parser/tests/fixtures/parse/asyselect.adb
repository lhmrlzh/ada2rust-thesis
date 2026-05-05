procedure Asyselect_Test is
   task Compute is
      entry Result (X : out Integer);
      entry Stop;
   end Compute;

   task body Compute is
      Value : Integer := 0;
   begin
      loop
         select
            accept Result (X : out Integer) do
               X := Value;
            end Result;
         or
            accept Stop;
            exit;
         or
            delay 0.1;
            Value := Value + 1;
         end select;
      end loop;
   end Compute;

   R : Integer;
begin
   -- Asynchronous select (9.7.4)
   select
      delay 2.0;
   then abort
      Compute.Result (R);
   end select;

   -- Entry call as statement
   Compute.Stop;
end Asyselect_Test;
