--  Frequent error recovery test for arena memory comparison.
--  Contains many small syntactic errors that trigger resync_past_semicolon.
--  In non-recycling mode, each recovery leaves dead entries in the arena.
--  ~400 lines, ~50+ error recovery events.
--  Expected: similar parse time, significantly different arena size.

procedure Error_Frequent is

   --------------------------------------------------------------------------
   --  Error batch 1: declarations with missing semicolons
   --------------------------------------------------------------------------

   procedure Batch_1 is
      X1 : Integer
      X2 : Integer;  -- missing ; after X1
      X3 : Integer := 0;
   begin
      X3 := X1 + X2;
   end Batch_1;

   procedure Batch_2 is
      Y1 : Integer
      Y2 : Integer
      Y3 : Integer;  -- two missing ;
   begin
      Y3 := Y1 + Y2;
   end Batch_2;

   function Batch_3 (A : Integer  B : Integer) return Integer is  -- missing ; between A and B
   begin
      return A + B;
   end Batch_3;

   procedure Batch_4 is
      Z1 : Integer
      Z2 : Integer
      Z3 : Integer
      Z4 : Integer := 0;  -- three missing ;
   begin
      Z4 := Z1 + Z2 + Z3;
   end Batch_4;

   --------------------------------------------------------------------------
   --  Error batch 2: bad statements in procedure bodies
   --------------------------------------------------------------------------

   procedure Batch_5 is
      X : Integer;
   begin
      X : Integer;  -- declaration in statement area triggers junk_declaration
      X := 1;
   end Batch_5;

   procedure Batch_6 is
      X : Integer;
   begin
      X + 1;   -- expression used as statement
      X := 2;
   end Batch_6;

   procedure Batch_7 is
      X : Integer;
   begin
      X * 2;   -- expression used as statement
      X := 3;
   end Batch_7;

   procedure Batch_8 is
      X : Integer;
   begin
      X / 2;   -- expression used as statement
      X := 4;
   end Batch_8;

   ----------------------------------------------------------------
   --  Error batch 3: parameter profile errors
   ----------------------------------------------------------------

   function Err_3_1 (A, B : Integer  C : Integer) return Integer is
   begin
      return A + B + C;
   end Err_3_1;

   procedure Err_3_2 (X : Integer Y : Integer Z : Integer) is
   begin
      null;
   end Err_3_2;

   function Err_3_3 (A : Integer B : Integer) return Integer is
   begin
      return A + B;
   end Err_3_3;

   procedure Err_3_4 (  : Integer) is  -- missing identifier
   begin
      null;
   end Err_3_4;

   ----------------------------------------------------------------
   --  Error batch 4: if/then/else structural errors
   ----------------------------------------------------------------

   procedure Err_4_1 (X : Integer) is
   begin
      if X > 0 then
      elsif X < 0 then
      end if;  -- missing statements in both branches (valid but minimal)
   end Err_4_1;

   procedure Err_4_2 (X : Integer) is
   begin
      if X > 0 then
         null;
      elsif X < 0 then
         null
      else                        -- missing ; after null
         null;
      end if;
   end Err_4_2;

   procedure Err_4_3 (X : Integer) is
   begin
      if then                      -- missing condition
         null;
      end if;
   end Err_4_3;

   ----------------------------------------------------------------
   --  Error batch 5: loop errors
   ----------------------------------------------------------------

   procedure Err_5_1 is
   begin
      for I 1 .. 10 loop          -- missing in
         null;
      end loop;
   end Err_5_1;

   procedure Err_5_2 is
   begin
      while loop                  -- missing condition
         null;
      end loop;
   end Err_5_2;

   procedure Err_5_3 is
   begin
      loop
         exit when;               -- missing condition after when
      end loop;
   end Err_5_3;

   ----------------------------------------------------------------
   --  Error batch 6: type declaration errors
   ----------------------------------------------------------------

   procedure Err_6_1 is
      type Bad_Rec is record
         A : Integer;
         : Float;                  -- missing component name
         B : Boolean;
      end record;
   begin
      null;
   end Err_6_1;

   procedure Err_6_2 is
      type Bad_Arr is array (1 .. ) of Integer;  -- missing upper bound
   begin
      null;
   end Err_6_2;

   procedure Err_6_3 is
      subtype Bad_Sub is Integer range 1 .. ;  -- missing upper bound
   begin
      null;
   end Err_6_3;

   ----------------------------------------------------------------
   --  Error batch 7: case statement errors
   ----------------------------------------------------------------

   procedure Err_7_1 (X : Integer) is
   begin
      case X is
         when  =>                  -- missing choice value
            null;
         when others =>
            null;
      end case;
   end Err_7_1;

   procedure Err_7_2 (X : Integer) is
   begin
      case X is
         when 1 | 2 | =>
            null;
         when others =>
            null;
      end case;
   end Err_7_2;

   ----------------------------------------------------------------
   --  Error batch 8: missing terminators in control flow
   ----------------------------------------------------------------

   procedure Err_8_1 is
   begin
      if True then
         return
      end if;                     -- missing ; after return
   end Err_8_1;

   procedure Err_8_2 is
   begin
      loop
         null
      end loop;                   -- missing ; after null
   end Err_8_2;

   procedure Err_8_3 is
   begin
      return
      null;                       -- missing ; after return (triggers resync)
   end Err_8_3;

   ----------------------------------------------------------------
   --  Error batch 9: case in expression context
   ----------------------------------------------------------------

   function Err_9_1 (X : Integer) return Integer is
   begin
      return X + ;                -- missing right operand
   end Err_9_1;

   function Err_9_2 (X : Integer) return Integer is
   begin
      return X * ;                -- missing right operand
   end Err_9_2;

   function Err_9_3 (X : Integer) return Integer is
   begin
      return (X + 1) * ;          -- missing last operand
   end Err_9_3;

   function Err_9_4 (X : Integer) return Integer is
   begin
      return X and then ;         -- missing right operand
   end Err_9_4;

   ----------------------------------------------------------------
   --  Error batch 10: mixed errors (valid procedures interspersed)
   ----------------------------------------------------------------

   procedure Valid_1 is
   begin
      null;
   end Valid_1;

   procedure Err_10_1 is
      X : Integer
      Y : Integer := 0;           -- missing ; after X decl
   begin
      Y := X;
   end Err_10_1;

   procedure Valid_2 is
   begin
      null;
   end Valid_2;

   procedure Err_10_2 is
      X : Integer;
   begin
      X := 1 + 2
      X := X + 1;                 -- missing ; after previous statement
   end Err_10_2;

   procedure Valid_3 is
   begin
      null;
   end Valid_3;

   procedure Err_10_3 is
   begin
      if True then
         null
      end if;                     -- missing ; after null
   end Err_10_3;

   procedure Valid_4 is
   begin
      null;
   end Valid_4;

   procedure Err_10_4 is
      type Arr is array (Positive range <>) of Integer;
      A : Arr (1 .. 10);
      B : Arr (1 .. );            -- missing upper bound
   begin
      null;
   end Err_10_4;

   procedure Valid_5 is
   begin
      null;
   end Valid_5;

   --------------------------------------------------------------------------
   --  Error batch 11: nested errors inside blocks
   --------------------------------------------------------------------------

   procedure Err_11_1 is
   begin
      declare
         X : Integer
         Y : Integer := 0;        -- missing ; after X
      begin
         Y := X;
      end;
   end Err_11_1;

   procedure Err_11_2 is
   begin
      declare
      begin
         X : Integer;             -- declaration in statement area
      end;
   end Err_11_2;

   procedure Err_11_3 is
   begin
      begin
         null
      end;                        -- missing ; after null
   end Err_11_3;

begin
   null;
end Error_Frequent;
