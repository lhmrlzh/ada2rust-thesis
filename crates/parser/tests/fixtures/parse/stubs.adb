procedure Stubs_Test is
   -- Subprogram body stub
   procedure Deferred (X : Integer) is separate;

   -- Package body stub
   package Helper is
      procedure Do_Work;
   end Helper;
   package body Helper is separate;

   -- Task body stub
   task Worker is
      entry Start;
   end Worker;
   task body Worker is separate;

   -- Protected body stub
   protected Lock is
      procedure Acquire;
   end Lock;
   protected body Lock is separate;

begin
   null;
end Stubs_Test;
