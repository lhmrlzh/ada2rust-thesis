procedure Task_Advanced_Test is
   Max_Count : constant Integer := 10;

   -- Protected with entry body (barrier)
   protected Bounded_Buffer is
      entry Put (X : Integer);
      entry Get (X : out Integer);
   private
      Data : Integer;
      Count : Integer := 0;
   end Bounded_Buffer;

   protected body Bounded_Buffer is
      entry Put (X : Integer) when Count < Max_Count is
      begin
         Data := X;
         Count := Count + 1;
      end Put;

      entry Get (X : out Integer) when Count > 0 is
      begin
         X := Data;
         Count := Count - 1;
      end Get;
   end Bounded_Buffer;

   -- Task for select statement tests
   task Server is
      entry Process (X : Integer);
      entry Shutdown;
   end Server;

   task body Server is
   begin
      loop
         select
            accept Process (X : Integer) do
               null;
            end Process;
         or
            accept Shutdown;
            exit;
         or
            terminate;
         end select;
      end loop;
   end Server;

   -- Timed entry call
   procedure Timed_Call is
   begin
      select
         Server.Process (42);
      or
         delay 5.0;
         null;
      end select;
   end Timed_Call;

   -- Conditional entry call
   procedure Conditional_Call is
   begin
      select
         Server.Process (7);
      else
         null;
      end select;
   end Conditional_Call;

   -- Entry family (with index specification)
   protected Family is
      entry Process (for I in 1 .. 10) (X : Integer);
   end Family;

   protected body Family is
      entry Process (for I in 1 .. 10) (X : Integer) when True is
      begin
         null;
      end Process;
   end Family;

   -- Requeue statement
   task Queue is
      entry Wait;
      entry Done;
   end Queue;

   task body Queue is
   begin
      accept Wait do
         requeue Done;
      end Wait;
      accept Done;
   end Queue;

   -- Abort statement
   task Worker is
      entry Do_Work;
   end Worker;

   task body Worker is
   begin
      loop
         select
            accept Do_Work;
         or
            terminate;
         end select;
      end loop;
   end Worker;

begin
   Timed_Call;
   Conditional_Call;
   abort Worker;
end Task_Advanced_Test;
