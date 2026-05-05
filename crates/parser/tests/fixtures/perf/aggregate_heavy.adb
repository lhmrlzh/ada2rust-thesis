--  Aggregate-heavy valid Ada code with moderate complexity.
--  Focus on record/array aggregates (real-world pattern) plus
--  enough type variety (enums, discriminants, access) to create
--  normal-parsing internal churn.
--  All valid — no syntax errors. ~500 lines

procedure Aggregate_Heavy is

   type Float2 is record X, Y : Float; end record;
   type Float3 is record X, Y, Z : Float; end record;
   type Float4 is record X, Y, Z, W : Float; end record;

   type Color is record
      R, G, B, A : Float;
   end record;

   type Material is record
      Ambient, Diffuse, Specular : Color;
      Shininess : Float;
   end record;

   type Vertex is record
      Position : Float3;
      Color    : Color;
      Normal   : Float3;
      Texcoord : Float2;
   end record;

   type Triangle is record
      V0, V1, V2 : Vertex;
      Mat        : Material;
   end record;

   type Light_Kind is (Directional, Point, Spot, Ambient);
   type Attenuation is record
      Constant, Linear, Quadratic : Float;
   end record;

   type Light (Kind : Light_Kind := Directional) is record
      Position   : Float3;
      Color      : Color;
      Intensity  : Float;
      Shadows    : Boolean;
      case Kind is
         when Directional =>
            Direction : Float3;
         when Point =>
            Atten : Attenuation;
            Radius : Float;
         when Spot =>
            Direction : Float3;
            Angle     : Float;
            Atten     : Attenuation;
         when Ambient =>
            null;
      end case;
   end record;

   type Camera is record
      Pos, Target, Up : Float3;
      Fov, NearClip, FarClip : Float;
   end record;

   subtype Point is Float3;
   type Polygon is array (1 .. 8) of Point;
   type Matrix4 is array (1 .. 4, 1 .. 4) of Float;
   type Polygon_Array is array (1 .. 20) of Polygon;
   type Vertex_Array is array (1 .. 50) of Vertex;
   type Color_Array is array (1 .. 32) of Color;
   type Light_Array  is array (1 .. 8) of Light (Directional);

   type Scene_Node;
   type Scene_Ptr is access Scene_Node;
   type Scene_Node is record
      Name     : String (1 .. 32);
      Children : array (1 .. 10) of Scene_Ptr;
      Parent   : Scene_Ptr;
      Mesh     : Vertex_Array;
      Material : Material;
   end record;

   ---------------------------------------------------------------------------
   --  Functions returning aggregates
   ---------------------------------------------------------------------------

   function V3 (X, Y, Z : Float) return Float3 is
   begin
      return (X => X, Y => Y, Z => Z);
   end V3;

   function Make_Color (R, G, B, A : Float) return Color is
   begin
      return (R => R, G => G, B => B, A => A);
   end Make_Color;

   function Make_Material (A, D, S : Color; Shin : Float) return Material is
   begin
      return (Ambient => A, Diffuse => D, Specular => S, Shininess => Shin);
   end Make_Material;

   function Make_Vertex (P : Float3; C : Color; N : Float3; T : Float2) return Vertex is
   begin
      return (Position => P, Color => C, Normal => N, Texcoord => T);
   end Make_Vertex;

   function Make_Light (Kind : Light_Kind; Pos : Float3; Col : Color; Int : Float)
      return Light is
   begin
      case Kind is
         when Directional =>
            return (Kind => Directional, Position => Pos, Color => Col,
                    Intensity => Int, Shadows => True,
                    Direction => V3 (0.0, -1.0, 0.0));
         when Point =>
            return (Kind => Point, Position => Pos, Color => Col,
                    Intensity => Int, Shadows => True,
                    Atten => (1.0, 0.09, 0.032), Radius => 50.0);
         when Spot =>
            return (Kind => Spot, Position => Pos, Color => Col,
                    Intensity => Int, Shadows => True,
                    Direction => V3 (0.0, -1.0, 0.0),
                    Angle => 45.0, Atten => (1.0, 0.09, 0.032));
         when Ambient =>
            return (Kind => Ambient, Position => Pos, Color => Col,
                    Intensity => Int, Shadows => False);
      end case;
   end Make_Light;

   ---------------------------------------------------------------------------
   --  Batch 1: Record aggregates with named association
   ---------------------------------------------------------------------------

   procedure Batch_Record_Aggregates is
      V : Vertex;
      M : Material;
      C : Camera;
      L : Light (Directional);
      T : Triangle;
      Avg_Pos : Float3;
   begin
      V := (Position => (X => 1.0, Y => 2.0, Z => 3.0) 
            Color    => (R => 0.8, G => 0.2, B => 0.1, A => 1.0),
            Normal   => (X => 0.0, Y => 1.0, Z => 0.0),
            Texcoord => (X => 0.5, Y => 0.5));

      M := (Ambient   => (R => 0.2, G => 0.2, B => 0.2, A => 1.0),
            Diffuse   => (R => 0.8, G => 0.6, B => 0.4, A => 1.0),
            Specular  => (R => 1.0, G => 1.0, B => 1.0, A => 1.0),
            Shininess => 32.0);

      C := (Pos      => (X => 0.0, Y => 0.0, Z => 10.0),
            Target   => (X => 0.0, Y => 0.0, Z => 0.0),
            Up       => (X => 0.0, Y => 1.0, Z => 0.0),
            Fov      => 90.0,
            NearClip => 0.1,
            FarClip  => 100.0);

      L := (Kind => Directional, Position => V3 (10.0, 20.0, 30.0),
            Color => Make_Color (1.0, 1.0, 1.0, 1.0), Intensity => 1.5,
            Shadows => True, Direction => V3 (0.0, -1.0, 0.0));

      T := (V0 => (Position => (X => 0.0, Y => 0.0, Z => 0.0),
                   Color    => (R => 1.0, G => 0.0, B => 0.0, A => 1.0),
                   Normal   => (X => 0.0, Y => 0.0, Z => 1.0),
                   Texcoord => (X => 0.0, Y => 0.0)),
            V1 => (Position => (X => 1.0, Y => 0.0, Z => 0.0),
                   Color    => (R => 0.0, G => 1.0, B => 0.0, A => 1.0),
                   Normal   => (X => 0.0, Y => 0.0, Z => 1.0),
                   Texcoord => (X => 1.0, Y => 0.0)),
            V2 => (Position => (X => 0.0, Y => 1.0, Z => 0.0),
                   Color    => (R => 0.0, G => 0.0, B => 1.0, A => 1.0),
                   Normal   => (X => 0.0, Y => 0.0, Z => 1.0),
                   Texcoord => (X => 0.0, Y => 1.0)),
            Mat => M);

      Avg_Pos := (X => (T.V0.Position.X + T.V1.Position.X + T.V2.Position.X) / 3.0,
                  Y => (T.V0.Position.Y + T.V1.Position.Y + T.V2.Position.Y) / 3.0,
                  Z => (T.V0.Position.Z + T.V1.Position.Z + T.V2.Position.Z) / 3.0);
   end Batch_Record_Aggregates;

   ---------------------------------------------------------------------------
   --  Batch 2: Array aggregates
   ---------------------------------------------------------------------------

   procedure Batch_Array_Aggregates is
      Poly  : Polygon;
      Polys : Polygon_Array;
      M4    : Matrix4;
      VA    : Vertex_Array;
      CA    : Color_Array;
   begin
      Poly := ((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0),
               (0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0));

      M4 := ((1.0, 0.0, 0.0, 0.0),
             (0.0, 1.0, 0.0, 0.0),
             (0.0, 0.0, 1.0, 0.0),
             (0.0, 0.0, 0.0, 1.0));

      CA := (1 => (R => 1.0, G => 0.0, B => 0.0, A => 1.0),
             2 => (R => 0.0, G => 1.0, B => 0.0, A => 1.0),
             3 => (R => 0.0, G => 0.0, B => 1.0, A => 1.0),
             4 => (R => 1.0, G => 1.0, B => 0.0, A => 1.0),
             5 => (R => 0.0, G => 1.0, B => 1.0, A => 1.0),
             6 => (R => 1.0, G => 0.0, B => 1.0, A => 1.0),
             7 => (R => 0.5, G => 0.5, B => 0.5, A => 1.0),
             8 => (R => 0.2, G => 0.2, B => 0.2, A => 1.0),
             9 => (R => 0.8, G => 0.6, B => 0.4, A => 1.0),
             10 => (R => 0.1, G => 0.3, B => 0.5, A => 1.0),
             others => (R => 0.0, G => 0.0, B => 0.0, A => 0.0));

      Polys := (1 => ((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0),
                      (0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0)),
                2 => ((1.0, 0.0, 0.0), (2.0, 0.0, 0.0), (2.0, 1.0, 0.0), (1.0, 1.0, 0.0),
                      (1.0, 0.0, 0.0), (2.0, 0.0, 0.0), (2.0, 1.0, 0.0), (1.0, 1.0, 0.0)),
                others => ((0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0),
                           (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)));
   end Batch_Array_Aggregates;

   ---------------------------------------------------------------------------
   --  Batch 3: Function calls returning aggregates
   ---------------------------------------------------------------------------

   procedure Batch_Function_Aggregates is
      V : Vertex;
      M : Material;
      L : Light (Directional);
      Lp : Light (Point);
   begin
      V := Make_Vertex (P => V3 (1.0, 2.0, 3.0),
                        C => Make_Color (0.8, 0.2, 0.1, 1.0),
                        N => V3 (0.0, 1.0, 0.0),
                        T => (X => 0.5, Y => 0.5));

      M := Make_Material (
         A => Make_Color (0.2, 0.2, 0.2, 1.0),
         D => Make_Color (0.8, 0.6, 0.4, 1.0),
         S => Make_Color (1.0, 1.0, 1.0, 1.0),
         Shin => 32.0);

      L := Make_Light (Directional, V3 (10.0, 20.0, 30.0),
                       Make_Color (1.0, 1.0, 1.0, 1.0), 1.5);
      Lp := Make_Light (Point, V3 (5.0, 5.0, 5.0),
                        Make_Color (1.0, 0.5, 0.0, 1.0), 0.8);
   end Batch_Function_Aggregates;

   ---------------------------------------------------------------------------
   --  Batch 4: Complex expressions with selected components and loops
   ---------------------------------------------------------------------------

   procedure Batch_Selected_Components is
      V  : Vertex;
      M  : Material;
      T  : Triangle;
      N, R1, R2, G : Float3;
      VA : Vertex_Array;
      Sum : Float;
   begin
      V := (Position => V3 (1.0, 2.0, 3.0),
            Color    => Make_Color (0.5, 0.5, 0.5, 1.0),
            Normal   => V3 (0.0, 1.0, 0.0),
            Texcoord => (X => 0.0, Y => 0.0));

      T := (V0 => V, V1 => V, V2 => V, Mat => M);

      N := V3 (T.V0.Normal.X + T.V1.Normal.X + T.V2.Normal.X,
               T.V0.Normal.Y + T.V1.Normal.Y + T.V2.Normal.Y,
               T.V0.Normal.Z + T.V1.Normal.Z + T.V2.Normal.Z);

      R1 := V3 (T.V0.Position.X * M.Ambient.R + T.V1.Position.Y * M.Ambient.G,
                T.V0.Position.Y * M.Ambient.G + T.V1.Position.Z * M.Ambient.B,
                T.V0.Position.Z * M.Ambient.B + T.V1.Position.X * M.Ambient.R);

      R2 := V3 (V.Position.X * M.Diffuse.R + V.Color.R * 1.5,
                V.Position.Y * M.Diffuse.G + V.Color.G * 1.5,
                V.Position.Z * M.Diffuse.B + V.Color.B * 1.5);

      G := V3 (T.V0.Texcoord.X * T.V1.Texcoord.Y - T.V2.Texcoord.X * T.V0.Texcoord.Y,
               T.V1.Texcoord.Y * T.V2.Texcoord.X - T.V0.Texcoord.Y * T.V1.Texcoord.X,
               T.V2.Texcoord.X * T.V0.Texcoord.Y - T.V1.Texcoord.X * T.V2.Texcoord.Y);

      Sum := 0.0;
      for I in VA'Range loop
         VA := (I => (Position => V3 (0.0, 0.0, 0.0),
                      Color    => Make_Color (1.0, 1.0, 1.0, 1.0),
                      Normal   => V3 (0.0, 1.0, 0.0),
                      Texcoord => (X => 0.0, Y => 0.0)),
                others => (Position => V3 (0.0, 0.0, 0.0),
                           Color    => Make_Color (0.0, 0.0, 0.0, 0.0),
                           Normal   => V3 (0.0, 0.0, 0.0),
                           Texcoord => (X => 0.0, Y => 0.0)));
         Sum := Sum + VA (I).Position.X + VA (I).Position.Y * VA (I).Texcoord.X;
      end loop;
   end Batch_Selected_Components;

   ---------------------------------------------------------------------------
   --  Batch 5: Large aggregates with discriminant records
   ---------------------------------------------------------------------------

   type Big_Record is record
      A, B, C, D, E, F, G, H : Integer;
      I, J, K, L, M, N, O, P : Float;
      Q, R, S, T             : Boolean;
   end record;

   type Buffer (Size : Positive) is record
      Length : Natural := 0;
      Data   : String (1 .. Size);
   end record;

   type Big_Array is array (1 .. 30) of Integer;

   procedure Batch_Large_Aggregates is
      Br : Big_Record;
      Ba : Big_Array;
      Buf : Buffer (100);
   begin
      Br := (A => 1, B => 2, C => 3, D => 4, E => 5, F => 6, G => 7, H => 8,
             I => 1.0, J => 2.0, K => 3.0, L => 4.0, M => 5.0, N => 6.0,
             O => 7.0, P => 8.0,
             Q => True, R => False, S => True, T => False);

      Ba := (1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
             11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
             21, 22, 23, 24, 25, 26, 27, 28, 29, 30);

      Buf := (Size => 100, Length => 0, Data => (others => ' '));
   end Batch_Large_Aggregates;

   ---------------------------------------------------------------------------
   --  Batch 6: Allocator expressions (create aggregate-like nodes)
   ---------------------------------------------------------------------------

   procedure Batch_Allocators is
      Root : Scene_Ptr;
      Node : Scene_Ptr;
   begin
      Root := new Scene_Node'(Name     => "Root                            ",
                               Children => (others => null),
                               Parent   => null,
                               Mesh     => (others => (Position => V3 (0.0, 0.0, 0.0),
                                                        Color => Make_Color (1.0,1.0,1.0,1.0),
                                                        Normal => V3 (0.0, 1.0, 0.0),
                                                        Texcoord => (X => 0.0, Y => 0.0))),
                               Material => (Ambient   => Make_Color (0.2,0.2,0.2,1.0),
                                            Diffuse   => Make_Color (0.8,0.6,0.4,1.0),
                                            Specular  => Make_Color (1.0,1.0,1.0,1.0),
                                            Shininess => 32.0));
      Node := new Scene_Node'(Name     => "Child                           ",
                               Children => (others => null),
                               Parent   => Root,
                               Mesh     => (others => (Position => V3 (0.0, 0.0, 0.0),
                                                        Color => Make_Color (1.0,1.0,1.0,1.0),
                                                        Normal => V3 (0.0, 1.0, 0.0),
                                                        Texcoord => (X => 0.0, Y => 0.0))),
                               Material => (Ambient   => Make_Color (0.2,0.2,0.2,1.0),
                                            Diffuse   => Make_Color (0.8,0.6,0.4,1.0),
                                            Specular  => Make_Color (1.0,1.0,1.0,1.0),
                                            Shininess => 16.0));
   end Batch_Allocators;

begin
   null;
end Aggregate_Heavy;
