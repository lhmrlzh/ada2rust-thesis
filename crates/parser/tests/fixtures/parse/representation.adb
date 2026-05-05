procedure Representation_Test is
   type Status is (Off, On, Standby);

   -- Enumeration representation clause
   for Status use (Off => 1, On => 2, Standby => 4);

   -- Record representation clause
   type Device_Register is record
      Status  : Integer range 0 .. 255;
      Control : Integer range 0 .. 255;
   end record;

   for Device_Register use record
      at mod 16;
      Status  at 0 range 0 .. 7;
      Control at 0 range 8 .. 15;
   end record;

   -- Address specification (at clause)
   Reg : Device_Register;
   for Reg use at 16#FF00#;

   -- Attribute definition clause
   for Status'Size use 8;

begin
   null;
end Representation_Test;
