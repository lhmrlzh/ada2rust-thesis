-- Ada95 异常抛出综合测试
procedure Exception_Raising is
   
   type Positive_Int is new Integer range 1 .. Integer'Last;
   
   function Divide(A : Integer; B : Integer) return Integer is
   begin
      if B = 0 then
         raise Constraint_Error;
      end if;
      return A / B;
   end Divide;
   
   procedure Check_Positive(N : Integer) is
   begin
      if N <= 0 then
         raise Constraint_Error;
      end if;
   end Check_Positive;
   
   procedure Process_Value(Value : Integer) is
   begin
      begin
         Check_Positive(Value);
      exception
         when Constraint_Error =>
            null;
         when others =>
            null;
      end;
   end Process_Value;
   
   X : Integer := 10;
   Y : Integer := 0;
   Z : Integer;
   
begin
   
   begin
      Z := Divide(X, Y);
   exception
      when Constraint_Error =>
         null;
      when others =>
         null;
   end;
   
   begin
      Process_Value(-5);
   exception
      when Constraint_Error =>
         null;
   end;
   
   begin
      if X < 0 then
         raise Program_Error;
      end if;
   exception
      when Program_Error =>
         null;
      when Storage_Error =>
         null;
      when others =>
         null;
   end;
   
end Exception_Raising;
