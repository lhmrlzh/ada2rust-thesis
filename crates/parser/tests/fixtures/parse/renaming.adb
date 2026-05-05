procedure Renaming_Test is
   -- Package renaming
   package IO renames Ada.Text_IO;

   -- Object renaming
   X : Integer := 10;
   Y : Integer renames X;

   -- Exception renaming
   My_Error : exception;
   Your_Error : exception renames My_Error;

   -- Subprogram renaming
   procedure Original (A : Integer) is
   begin
      null;
   end Original;
   procedure Alias (A : Integer) renames Original;

   -- Use type clause
   declare
      type Meters is new Float;
      function "+" (A, B : Meters) return Meters is
      begin
         return A + B;
      end "+";
   begin
      use type Meters;
      null;
   end;

begin
   Original (Y);
   Alias (X);
end Renaming_Test;
