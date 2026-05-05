procedure Tasks_Test is
   -- Task type
   task type Worker is
      entry Start (Id : Integer);
      entry Done;
   end Worker;

   task body Worker is
      My_Id : Integer;
   begin
      accept Start (Id : Integer) do
         My_Id := Id;
      end Start;
      accept Done;
   end Worker;

   W : Worker;

   -- Protected type declaration (type form)
   protected type Counter_Type is
      procedure Increment;
      function Value return Integer;
   private
      Count : Integer := 0;
   end Counter_Type;

   protected body Counter_Type is
      procedure Increment is begin Count := Count + 1; end Increment;
      function Value return Integer is begin return Count; end Value;
   end Counter_Type;

   CT : Counter_Type;

   -- Protected single object
   protected Counter is
      procedure Increment;
      function Value return Integer;
   private
      Count : Integer := 0;
   end Counter;

   protected body Counter is
      procedure Increment is
      begin
         Count := Count + 1;
      end Increment;

      function Value return Integer is
      begin
         return Count;
      end Value;
   end Counter;

   -- Select statement
   task Server is
      entry Process (X : Integer);
   end Server;

   task body Server is
   begin
      select
         accept Process (X : Integer) do
            null;
         end Process;
      or
         terminate;
      end select;
   end Server;

begin
   W.Start (1);
   delay 1.0;
   W.Done;
   delay until 0.0;
end Tasks_Test;
