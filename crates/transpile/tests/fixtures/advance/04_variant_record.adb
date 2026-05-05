with Ada.Text_IO; use Ada.Text_IO;
-- Test variant record: discriminated record with case-based variant part
-- Verifies: enumeration type, record with discriminant, variant part,
--           builder pattern initialization, variant field getter/setter
procedure VariantRecord_Test is
   -- Enumeration type for shape discrimination
   type Shape_Kind is (Circle, Rect);
   -- Discriminated record: Kind chooses active variant
   type Shape (Kind : Shape_Kind := Circle) is record
      case Kind is
         when Circle =>
            Radius : Integer;   -- radius of circle
         when Rect =>
            Width, Height : Integer;  -- dimensions of rectangle
      end case;
   end record;
   -- Construct shape with Circle variant
   S : Shape(Kind => Circle);
begin
   -- Set variant field via generated setter
   S.Radius := 5;
   -- Output radius using generated getter
   Put_Line("radius=" & Integer'Image(S.Radius));
end VariantRecord_Test;
