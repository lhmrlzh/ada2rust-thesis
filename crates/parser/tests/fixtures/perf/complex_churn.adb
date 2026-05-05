--  Complex expression churn test for arena recycling comparison.
--  Contains many nested expressions in contexts where temporary AST nodes
--  are created and then cleaned up during error recovery.
--  ~500 lines, designed to maximize the arena_total difference between
--  recycle and no-recycle modes.
--
--  Key patterns:
--  1. Complex if-conditions followed by => (triggers Err(Resync) after full
--     expression parse, causing scope_abort to remove all condition nodes)
--  2. Deeply nested record definitions with complex default expressions
--  3. Array aggregate expressions with many components

procedure Complex_Churn is

   --  Helper types for complex expressions
   type Smallint is range -1000 .. 1000;

   type Rec_Level_3 is record
      A, B, C : Integer;
      D, E, F : Float;
   end record;

   type Rec_Level_2 is record
      X : Rec_Level_3;
      Y : Rec_Level_3;
      Z : Rec_Level_3;
   end record;

   type Rec_Level_1 is record
      P : Rec_Level_2;
      Q : Rec_Level_2;
   end record;

   type Int_Array is array (1 .. 20) of Integer;
   type Rec_Array is array (1 .. 10) of Rec_Level_3;

   --  Helper functions that create many AST nodes when parsed
   function F (X : Integer) return Integer is
   begin
      return X * 2;
   end F;

   function G (A, B, C : Integer) return Integer is
   begin
      return A + B * C;
   end G;

   function H (X : Float) return Float is
   begin
      return X * 1.5;
   end H;

   --------------------------------------------------------------------------
   --  Batch 1: Complex if-conditions followed by =>
   --  Each condition is a valid Ada expression that builds many AST nodes.
   --  The => triggers Err(Resync) and scope_abort destroys them all.
   --------------------------------------------------------------------------

   procedure Batch_1 is
      A, B, C : Integer;
      D, E, F : Float;
      R : Rec_Level_1;
   begin
      A := 1; B := 2; C := 3;
      D := 1.0; E := 2.0; F := 3.0;

      --  Each of these conditions builds ~20-30 AST nodes before the error
      if F(A) + F(B) * F(C) - F(G(A, B, C)) / F(10) =>  -- should be THEN
         null;
      end if;

      if G(A, B, C) + G(F(A), F(B), F(C)) - G(C, B, A) * F(100) =>  -- should be THEN
         null;
      end if;

      if F(G(A, B, C)) * F(G(C, B, A)) + F(G(B, A, C)) / F(2) =>  -- should be THEN
         null;
      end if;

      if Integer (D + E * F - H (D * E + F)) =>  -- should be THEN
         null;
      end if;

      if A + B - C * A / B + F(A) - F(B) + G(A, B, C) - G(C, B, A) =>  -- should be THEN
         null;
      end if;

   end Batch_1;

   --------------------------------------------------------------------------
   --  Batch 2: Complex array aggregates and operations
   --  Array expressions create compound nodes for each element
   --------------------------------------------------------------------------

   procedure Batch_2 is
      Arr : Int_Array;
      Rarr : Rec_Array;
   begin
      Arr := (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20);

      if F(Arr(1)) + F(Arr(2)) + F(Arr(3)) + F(Arr(4)) + F(Arr(5)) + F(Arr(10)) =>  -- error
         null;
      end if;

      if G(Arr(1), Arr(2), Arr(3)) * G(Arr(4), Arr(5), Arr(6)) =>
         null;
      end if;

      if Arr(1) + Arr(2) + Arr(3) + Arr(4) + Arr(5) + Arr(6) + Arr(7) + Arr(8) =>
         null;
      end if;

      if F(G(Arr(10), Arr(11), Arr(12))) - F(G(Arr(13), Arr(14), Arr(15))) =>
         null;
      end if;

      if Arr'First + Arr'Last + Arr'Length + Arr'Range'Length =>
         null;
      end if;

   end Batch_2;

   --------------------------------------------------------------------------
   --  Batch 3: Complex record component access chains
   --  Selected components build many name resolution nodes
   --------------------------------------------------------------------------

   procedure Batch_3 is
      R : Rec_Level_1;
   begin
      R.P.X.A := 1; R.P.X.B := 2; R.P.X.C := 3;
      R.P.Y.D := 4.0; R.P.Y.E := 5.0; R.P.Y.F := 6.0;
      R.Q.Z.A := 7; R.Q.Z.B := 8; R.Q.Z.C := 9;

      if R.P.X.A + R.P.X.B * R.P.X.C + R.Q.Z.A - R.Q.Z.B * F(R.Q.Z.C) =>
         null;
      end if;

      if R.P.X.A * R.P.Y.D + R.P.X.B * R.P.Y.E + R.P.X.C * R.P.Y.F =>
         null;
      end if;

      if Integer (R.P.Y.D * R.P.Y.E + R.P.Y.F) + F(R.P.X.A) =>
         null;
      end if;

      if F(G(R.P.X.A, R.P.X.B, R.P.X.C)) * G(R.Q.Z.A, R.Q.Z.B, R.Q.Z.C) =>
         null;
      end if;

      if R.P.X.A + R.P.Y.D + R.Q.Z.A + R.Q.Z.B + R.P.X.B + R.P.Y.E + R.Q.Z.C =>
         null;
      end if;

   end Batch_3;

   --------------------------------------------------------------------------
   --  Batch 4: Nested if conditions with sub-expressions
   --  Creates even deeper expression trees
   --------------------------------------------------------------------------

   procedure Batch_4 is
      X, Y, Z : Integer;
   begin
      X := 10; Y := 20; Z := 30;

      if F (G (X, Y, Z)) + G (F (X), F (Y), F (Z)) * F (G (Z, Y, X)) =>
         null;
      end if;

      if F (F (F (F (F (X))))) + G (G (G (Y, Y, Y), G (Z, Z, Z), G (X, X, X)), X, Z) =>
         null;
      end if;

      if X + Y * Z - F(X) * G(Y, Z, X) + F(G(X, Y, Z)) * G(F(X), F(Y), F(Z)) =>
         null;
      end if;

      if Integer (Float (X) * 1.5 + Float (Y) * 2.5 - Float (Z) * 3.5) =>
         null;
      end if;

      if G (F (X + Y), F (Y + Z), F (Z + X)) * G (F (X * Y), F (Y * Z), F (Z * X)) =>
         null;
      end if;

   end Batch_4;

   --------------------------------------------------------------------------
   --  Batch 5: Complex record type definitions with default expressions
   --  Large type definitions that go through subtype_mark_resync and
   --  related type-parsing that may create and clean up temp nodes
   --------------------------------------------------------------------------

   type Point is record
      X, Y : Integer;
   end record;

   type Polygon is array (1 .. 10) of Point;

   procedure Batch_5 is
      P : Polygon;
      Sum : Integer;
   begin
      Sum := 0;
      for I in P'Range loop
         Sum := Sum + P(I).X + P(I).Y;
      end loop;

      if P(1).X + P(2).Y * P(3).X - P(4).Y + F(P(5).X) + G(P(6).X, P(7).Y, P(8).X) =>
         null;
      end if;

      if P(1).X * P(2).X + P(3).X * P(4).X + P(5).X * P(6).X + P(7).X * P(8).X =>
         null;
      end if;

      if F(P(1).X + P(2).X) + F(P(3).X + P(4).X) + G(P(5).X, P(6).Y, P(7).X) =>
         null;
      end if;

      if Integer (Float (P(1).X) * 1.5) + Integer (Float (P(2).Y) * 2.5) =>
         null;
      end if;

   end Batch_5;

   --------------------------------------------------------------------------
   --  Batch 6: Expression-heavy assignments (these survive, don't create holes)
   --  but they exercise the parser's normal path so the difference between
   --  recycle/no-recycle with baseline is easier to interpret
   --------------------------------------------------------------------------

   procedure Batch_6 is
      A, B, C, D : Integer;
      E, Fv, Gv  : Float;
      R : Rec_Level_1;
      Arr : Int_Array;
   begin
      A := 1; B := 2; C := 3; D := 4;
      E := 1.0; Fv := 2.0; Gv := 3.0;
      Arr := (others => 0);

      A := F(G(F(A), F(B), F(C))) + G(F(B), F(C), F(D)) - F(G(F(C), F(D), F(A)));
      B := G(F(F(F(F(A)))), F(F(F(F(B)))), F(F(F(F(C)))));
      C := Integer (E * Fv + Gv * Float (A) + Float (B) * 2.0);
      D := R.P.X.A + R.P.X.B * R.P.Y.C + R.Q.Z.A - R.Q.Z.B + R.P.Y.D + R.Q.Z.E;
      A := Arr(1) + Arr(2) * Arr(3) - Arr(4) / Arr(5) + F(Arr(6)) * G(Arr(7), Arr(8), Arr(9));

      R.P.X.A := F(G(A, B, C)) + G(F(B), F(C), F(A)) - F(A) * G(B, C, D);
      R.Q.Z.B := Integer (Float (R.P.X.A) * E + Float (R.P.X.C) * Fv);
      R.P.Y.D := H (Float (R.Q.Z.A) * 1.5 + Float (Arr(10)) * 2.5);
   end Batch_6;

   --------------------------------------------------------------------------
   --  Batch 7: Large nested if-expression condition with => error
   --  The deepest expression tree possible
   --------------------------------------------------------------------------

   procedure Batch_7 is
      A, B, C : Integer;
      Arr : Int_Array;
   begin
      A := 10; B := 20; C := 30;
      Arr := (others => 5);

      --  Deeply nested with arrays, records, and function calls
      if F(G(Arr(1 + F(A)), Arr(2 + F(B)), Arr(3 + F(C)))) + G(F(Arr(4)), F(Arr(5)), F(Arr(6))) =>
         null;
      end if;

      if Integer (Float (F(G(A, B, C))) * 1.5 + Float (G(F(A), F(B), F(C))) * 2.5) =>
         null;
      end if;

      if F(F(F(F(F(F(F(F(F(F(10)))))))))) + G(G(G(G(G(A, B, C), G(C, B, A), G(A, C, B)), F(F(20)), F(F(30))), Arr(1), Arr(20)), A, B) =>
         null;
      end if;

   end Batch_7;

begin
   null;
end Complex_Churn;
