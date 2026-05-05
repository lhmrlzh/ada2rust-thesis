procedure Pragmas_Test is
   X : Integer := 0;
begin
   -- Simple pragma
   pragma Assert (X >= 0);

   -- Pragma with named argument
   pragma Warnings (Off, "some message");

   -- Pragma with identifier argument
   pragma Suppress (Elaboration_Check);
   pragma Suppress (Elaboration_Check, On => X);
end Pragmas_Test;
