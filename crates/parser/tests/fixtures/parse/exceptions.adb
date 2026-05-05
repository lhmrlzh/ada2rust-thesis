procedure Exceptions_Test is
   -- Exception declaration
   Custom_Error : exception;

   -- Raise statement in procedure
   procedure Might_Fail is
   begin
      raise Custom_Error;
   end Might_Fail;

   -- Handled sequence of statements
   procedure Safe_Call is
   begin
      Might_Fail;
   exception
      when Custom_Error =>
         null;
      when E : others =>
         raise;
   end Safe_Call;

begin
   Safe_Call;
end Exceptions_Test;
