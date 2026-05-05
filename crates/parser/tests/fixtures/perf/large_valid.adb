--  Large valid Ada95 program for arena performance baseline.
--  Contains many declarations, types, and subprograms to stress
--  the arena allocator under normal (no-error) conditions.
--  ~900 lines, targets 5000+ AST nodes.

procedure Large_Valid is

   --------------------------------------------------------------------------
   --  Type definitions (20+ types)
   --------------------------------------------------------------------------

   type Signed_8  is range -128 .. 127;
   type Signed_16 is range -32768 .. 32767;
   type Signed_32 is range -2147483648 .. 2147483647;

   type Unsigned_16 is mod 65536;
   type Unsigned_32 is mod 4294967296;

   type Weekday is (Monday, Tuesday, Wednesday, Thursday, Friday, Saturday, Sunday);
   type Month   is (Jan, Feb, Mar, Apr, May, Jun, Jul, Aug, Sep, Oct, Nov, Dec);

   subtype Workday is Weekday range Monday .. Friday;

   type Vector is array (1 .. 16) of Integer;
   type Matrix is array (1 .. 8, 1 .. 8) of Float;

   type Complex is record
      Re : Float;
      Im : Float;
   end record;

   type Point is record
      X : Integer;
      Y : Integer;
      Z : Integer;
   end record;

   type Rectangle is record
      X1 : Integer;
      Y1 : Integer;
      X2 : Integer;
      Y2 : Integer;
   end record;

   type Queue_Entry (Max : Positive) is record
      Head : Natural := 0;
      Tail : Natural := 0;
      Data : String (1 .. Max);
   end record;

   type Tree_Node;
   type Tree_Ptr is access Tree_Node;
   type Tree_Node is record
      Value : Integer;
      Left  : Tree_Ptr;
      Right : Tree_Ptr;
   end record;

   type List_Node;
   type List_Ptr is access List_Node;
   type List_Node is record
      Value : Integer;
      Next  : List_Ptr;
   end record;

   type String_Ptr is access String;

   --------------------------------------------------------------------------
   --  Utility subprograms (40+ functions/procedures)
   --------------------------------------------------------------------------

   function Min (A, B : Integer) return Integer is
   begin
      if A < B then return A; else return B; end if;
   end Min;

   function Max (A, B : Integer) return Integer is
   begin
      if A > B then return A; else return B; end if;
   end Max;

   function Clamp (V, Lo, Hi : Integer) return Integer is
   begin
      if V < Lo then return Lo; elsif V > Hi then return Hi; else return V; end if;
   end Clamp;

   function Abs_Val (X : Integer) return Integer is
   begin
      if X < 0 then return -X; else return X; end if;
   end Abs_Val;

   function Is_Even (X : Integer) return Boolean is
   begin
      return (X mod 2) = 0;
   end Is_Even;

   function Is_Odd (X : Integer) return Boolean is
   begin
      return (X mod 2) /= 0;
   end Is_Odd;

   function Factorial (N : Positive) return Positive is
   begin
      if N <= 1 then return 1; else return N * Factorial (N - 1); end if;
   end Factorial;

   function Gcd (A, B : Integer) return Integer is
      X : Integer := A;
      Y : Integer := B;
      T : Integer;
   begin
      while Y /= 0 loop
         T := Y;
         Y := X mod Y;
         X := T;
      end loop;
      return X;
   end Gcd;

   function Lcm (A, B : Integer) return Integer is
   begin
      return (A * B) / Gcd (A, B);
   end Lcm;

   function Is_Prime (N : Positive) return Boolean is
   begin
      if N < 2 then return False; end if;
      for I in 2 .. N - 1 loop
         if N mod I = 0 then
            return False;
         end if;
      end loop;
      return True;
   end Is_Prime;

   function Power (Base : Integer; Exp : Natural) return Integer is
      Result : Integer := 1;
   begin
      for I in 1 .. Exp loop
         Result := Result * Base;
      end loop;
      return Result;
   end Power;

   --------------------------------------------------------------------------
   --  Math helper functions
   --------------------------------------------------------------------------

   function Deg_To_Rad (Deg : Float) return Float is
   begin
      return Deg * 3.1415926535 / 180.0;
   end Deg_To_Rad;

   function Rad_To_Deg (Rad : Float) return Float is
   begin
      return Rad * 180.0 / 3.1415926535;
   end Rad_To_Deg;

   function Lerp (A, B, T : Float) return Float is
   begin
      return A + (B - A) * T;
   end Lerp;

   function Sq (X : Float) return Float is
   begin
      return X * X;
   end Sq;

   function Cube (X : Float) return Float is
   begin
      return X * X * X;
   end Cube;

   function Is_Positive (X : Integer) return Boolean is
   begin
      return X > 0;
   end Is_Positive;

   function Is_Negative (X : Integer) return Boolean is
   begin
      return X < 0;
   end Is_Negative;

   function Is_Zero (X : Integer) return Boolean is
   begin
      return X = 0;
   end Is_Zero;

   function Sign (X : Integer) return Integer is
   begin
      if X > 0 then return 1; elsif X < 0 then return -1; else return 0; end if;
   end Sign;

   function Wrap (V, Lo, Hi : Integer) return Integer is
      R : Integer := Hi - Lo + 1;
   begin
      if V < Lo then return Hi - ((Lo - V - 1) mod R); end if;
      return Lo + ((V - Lo) mod R);
   end Wrap;

   --------------------------------------------------------------------------
   --  String utility functions
   --------------------------------------------------------------------------

   function Char_Code (C : Character) return Natural is
   begin
      return Character'Pos (C);
   end Char_Code;

   function Is_Digit (C : Character) return Boolean is
   begin
      return C in '0' .. '9';
   end Is_Digit;

   function Is_Letter (C : Character) return Boolean is
   begin
      return C in 'a' .. 'z' or else C in 'A' .. 'Z';
   end Is_Letter;

   function Is_Upper (C : Character) return Boolean is
   begin
      return C in 'A' .. 'Z';
   end Is_Upper;

   function To_Lower (C : Character) return Character is
   begin
      if C in 'A' .. 'Z' then
         return Character'Val (Character'Pos (C) + 32);
      else
         return C;
      end if;
   end To_Lower;

   function To_Upper (C : Character) return Character is
   begin
      if C in 'a' .. 'z' then
         return Character'Val (Character'Pos (C) - 32);
      else
         return C;
      end if;
   end To_Upper;

   function Is_Whitespace (C : Character) return Boolean is
   begin
      return C = ' ' or else C = ASCII.HT or else C = ASCII.LF;
   end Is_Whitespace;

   function Is_Alphanum (C : Character) return Boolean is
   begin
      return Is_Digit (C) or else Is_Letter (C);
   end Is_Alphanum;

   function Hex_Val (C : Character) return Natural is
   begin
      if C in '0' .. '9' then
         return Character'Pos (C) - Character'Pos ('0');
      elsif C in 'a' .. 'f' then
         return Character'Pos (C) - Character'Pos ('a') + 10;
      elsif C in 'A' .. 'F' then
         return Character'Pos (C) - Character'Pos ('A') + 10;
      else
         return 0;
      end if;
   end Hex_Val;

   --------------------------------------------------------------------------
   --  Vector math functions
   --------------------------------------------------------------------------

   function Vec_Add (A, B : Vector) return Vector is
      R : Vector;
   begin
      for I in Vector'Range loop
         R (I) := A (I) + B (I);
      end loop;
      return R;
   end Vec_Add;

   function Vec_Sub (A, B : Vector) return Vector is
      R : Vector;
   begin
      for I in Vector'Range loop
         R (I) := A (I) - B (I);
      end loop;
      return R;
   end Vec_Sub;

   function Vec_Dot (A, B : Vector) return Integer is
      S : Integer := 0;
   begin
      for I in Vector'Range loop
         S := S + A (I) * B (I);
      end loop;
      return S;
   end Vec_Dot;

   function Vec_Scale (V : Vector; S : Integer) return Vector is
      R : Vector;
   begin
      for I in Vector'Range loop
         R (I) := V (I) * S;
      end loop;
      return R;
   end Vec_Scale;

   --------------------------------------------------------------------------
   --  Complex number operations
   --------------------------------------------------------------------------

   function Cpx_Add (A, B : Complex) return Complex is
   begin
      return (Re => A.Re + B.Re, Im => A.Im + B.Im);
   end Cpx_Add;

   function Cpx_Sub (A, B : Complex) return Complex is
   begin
      return (Re => A.Re - B.Re, Im => A.Im - B.Im);
   end Cpx_Sub;

   function Cpx_Mul (A, B : Complex) return Complex is
   begin
      return (Re => A.Re * B.Re - A.Im * B.Im,
              Im => A.Re * B.Im + A.Im * B.Re);
   end Cpx_Mul;

   function Cpx_Conj (A : Complex) return Complex is
   begin
      return (Re => A.Re, Im => -A.Im);
   end Cpx_Conj;

   function Cpx_Norm (A : Complex) return Float is
   begin
      return A.Re * A.Re + A.Im * A.Im;
   end Cpx_Norm;

   --------------------------------------------------------------------------
   --  Queue operations
   --------------------------------------------------------------------------

   procedure Queue_Init (Q : in out Queue_Entry; Max : Positive) is
   begin
      Q.Head := 0;
      Q.Tail := 0;
   end Queue_Init;

   function Queue_Empty (Q : Queue_Entry) return Boolean is
   begin
      return Q.Head = Q.Tail;
   end Queue_Empty;

   function Queue_Full (Q : Queue_Entry) return Boolean is
   begin
      return (Q.Tail + 1) mod Q.Max = Q.Head;
   end Queue_Full;

   procedure Queue_Push (Q : in out Queue_Entry; Item : Character) is
   begin
      if not Queue_Full (Q) then
         Q.Data (Q.Tail + 1) := Item;
         Q.Tail := (Q.Tail + 1) mod Q.Max;
      end if;
   end Queue_Push;

   --------------------------------------------------------------------------
   --  Sorting algorithms
   --------------------------------------------------------------------------

   procedure Bubble_Sort (A : in out Vector) is
      Tmp : Integer;
   begin
      for I in reverse A'First + 1 .. A'Last loop
         for J in A'First .. I - 1 loop
            if A (J) > A (J + 1) then
               Tmp := A (J);
               A (J) := A (J + 1);
               A (J + 1) := Tmp;
            end if;
         end loop;
      end loop;
   end Bubble_Sort;

   procedure Selection_Sort (A : in out Vector) is
      Min_Idx : Positive;
      Tmp     : Integer;
   begin
      for I in A'Range loop
         Min_Idx := I;
         for J in I + 1 .. A'Last loop
            if A (J) < A (Min_Idx) then
               Min_Idx := J;
            end if;
         end loop;
         Tmp := A (I);
         A (I) := A (Min_Idx);
         A (Min_Idx) := Tmp;
      end loop;
   end Selection_Sort;

   --------------------------------------------------------------------------
   --  Tree operations
   --------------------------------------------------------------------------

   procedure Tree_Insert (Root : in out Tree_Ptr; Value : Integer) is
   begin
      if Root = null then
         Root := new Tree_Node'(Value => Value, Left => null, Right => null);
      elsif Value < Root.Value then
         Tree_Insert (Root.Left, Value);
      else
         Tree_Insert (Root.Right, Value);
      end if;
   end Tree_Insert;

   function Tree_Search (Root : Tree_Ptr; Value : Integer) return Boolean is
   begin
      if Root = null then
         return False;
      elsif Root.Value = Value then
         return True;
      elsif Value < Root.Value then
         return Tree_Search (Root.Left, Value);
      else
         return Tree_Search (Root.Right, Value);
      end if;
   end Tree_Search;

   --------------------------------------------------------------------------
   --  Deeply nested control flow
   --------------------------------------------------------------------------

   function Deep_Nest1 (A, B, C, D : Integer) return Integer is
      Result : Integer := 0;
   begin
      for I in 1 .. 10 loop
         for J in 1 .. 10 loop
            for K in 1 .. 10 loop
               Result := Result + I * J * K;
            end loop;
         end loop;
      end loop;
      return Result;
   end Deep_Nest1;

   function Deep_Nest2 (X : Integer) return Integer is
   begin
      if X > 100 then
         return X - 100;
      elsif X > 50 then
         if X > 75 then
            return X - 50;
         else
            return X - 25;
         end if;
      elsif X > 20 then
         return X - 10;
      else
         return X;
      end if;
   end Deep_Nest2;

   function Deep_Nest3 (X : Integer) return Integer is
      Result : Integer := X;
   begin
      case X mod 4 is
         when 0 =>
            for I in 1 .. 10 loop
               Result := Result + I;
            end loop;
         when 1 =>
            declare
               T : Integer := X * 2;
            begin
               Result := T;
            end;
         when 2 =>
            if X > 0 then
               Result := Factorial (X);
            end if;
         when others =>
            null;
      end case;
      return Result;
   end Deep_Nest3;

   --------------------------------------------------------------------------
   --  Procedures with side effects
   --------------------------------------------------------------------------

   procedure Swap (A, B : in out Integer) is
      T : Integer := A;
   begin
      A := B;
      B := T;
   end Swap;

   procedure Inc (X : in out Integer; V_Delta : Integer := 1) is
   begin
      X := X + V_Delta;
   end Inc;

   procedure Dec (X : in out Integer; V_Delta : Integer := 1) is
   begin
      X := X - V_Delta;
   end Dec;

   procedure Zero_Range (A : in out Vector; Lo, Hi : Positive) is
   begin
      for I in Lo .. Hi loop
         A (I) := 0;
      end loop;
   end Zero_Range;

   procedure Fill_Range (A : in out Vector; Lo, Hi : Positive; V : Integer) is
   begin
      for I in Lo .. Hi loop
         A (I) := V;
      end loop;
   end Fill_Range;

   procedure Reverse_Vector (A : in out Vector) is
      Tmp : Integer;
   begin
      for I in A'First .. A'Last / 2 loop
         Tmp := A (I);
         A (I) := A (A'Last - I + 1);
         A (A'Last - I + 1) := Tmp;
      end loop;
   end Reverse_Vector;

   --------------------------------------------------------------------------
   --  Validation procedures with control flow
   --------------------------------------------------------------------------

   procedure Validate_Range (V : Integer; Lo, Hi : Integer; Ok : out Boolean) is
   begin
      if V >= Lo and then V <= Hi then
         Ok := True;
      else
         Ok := False;
      end if;
   end Validate_Range;

   procedure Assert_Equal (A, B : Integer; Msg : String) is
   begin
      if A /= B then
         raise Constraint_Error;
      end if;
   end Assert_Equal;

   procedure Assert_Not_Equal (A, B : Integer; Msg : String) is
   begin
      if A = B then
         raise Constraint_Error;
      end if;
   end Assert_Not_Equal;

   procedure Assert_True (Cond : Boolean; Msg : String) is
   begin
      if not Cond then
         raise Constraint_Error;
      end if;
   end Assert_True;

   --------------------------------------------------------------------------
   --  Main program
   --------------------------------------------------------------------------

   A, B, C : Integer;
   Pt      : Point;
   V1, V2  : Vector;

begin
   A := 42;
   B := 17;
   C := Clamp (A + B, 0, 100);
   Swap (A, B);
   Pt := (X => 1, Y => 2, Z => 3);

   for I in Vector'Range loop
      V1 (I) := I * 10;
      V2 (I) := I * 2;
   end loop;

   V1 := Vec_Add (V1, V2);
   V1 := Vec_Scale (V1, 2);

   A := Deep_Nest1 (1, 2, 3, 4);
   B := Deep_Nest2 (A);
   C := Deep_Nest3 (B);

   declare
      Ok_Flag : Boolean;
   begin
      Validate_Range (A, 0, 1000, Ok_Flag);
   end;
end Large_Valid;
