with Ada.Text_IO; use Ada.Text_IO;
-- Case statement with range choices: low/mid/high classification

procedure CaseRange is
   N : Integer := 45;
begin
   -- Case with range patterns 0..29, 30..69, 70..100
   case N is
      when 0 .. 29   =>
         Put_Line ("low");

      when 30 .. 69  =>
         Put_Line ("mid");

      when 70 .. 100 =>
         Put_Line ("high");

      when others    =>
         Put_Line ("out");
   end case;
end CaseRange;
