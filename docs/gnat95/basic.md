# 使用说明

此文档参照[GNAT95](../references/citations/gcc/gcc-4.0.0/gcc/ada)的实现提供相关常量的细节描述，但后续标准或许有改动，需要进一步确认

**路径约定**：本文档涉及到的文件路径采用前缀+实际路径的形式，如果需要替换可以换成自己的路径

- gcc：`../references/citations/`

# 数值相关约束

## Integer

参考代码如下：
[ada/ttypes.ads](../references/citations/gcc/gcc-4.0.0/gcc/ada/ttypes.ads)
[ada/targtyps.c](../references/citations/gcc/gcc-4.0.0/gcc/ada/targtyps.c)
[ada/gigi.h](../references/citations/gcc/gcc-4.0.0/gcc/ada/gigi.h)

```Ada
Standard_Integer_Size = INT_TYPE_SIZE
Standard_Long_Integer_Size = ADA_LONG_TYPE_SIZE
Standard_Long_Long_Integer_Size = LONG_LONG_TYPE_SIZE -- 等价于root_integer
System_Max_Binary_Modulus_Power = LONG_LONG_TYPE_SIZE
System_Max_Nonbinary_Modulus_Power = INT_TYPE_SIZE - 1
```

## Real

```Ada
Standard_Float_Size = FLOAT_TYPE_SIZE
Standard_Float_Digits = 6
Standard_Long_Float_Size = DOUBLE_TYPE_SIZE
Standard_Long_Float_Digits = 15
Standard_Long_Long_Float_Size = DOUBLE_TYPE_SIZE
Standard_Long_Long_Float_Digits = 15
```

浮点精度相关设定

```Ada
function Digits_From_Size (Size : Pos) return Pos is
begin
    if    Size =  32 then return  6;
    elsif Size =  48 then return  9;
    elsif Size =  64 then return 15;
    elsif Size =  96 then return 18;
    elsif Size = 128 then return 18;
    else
        raise Program_Error;
    end if;
end Digits_From_Size;
```

浮点相关常量设定

```Ada
----------------------------------
-- Universal Integer Attributes --
----------------------------------
IEEES_Digits            : constant := 6;
IEEEL_Digits            : constant := 15;
IEEEX_Digits            : constant := 18;
IEEES_Machine_Emax      : constant := 128;
IEEEL_Machine_Emax      : constant := 1024;
IEEEX_Machine_Emax      : constant := 16384;
IEEES_Machine_Emin      : constant := -125;
IEEEL_Machine_Emin      : constant := -1021;
IEEEX_Machine_Emin      : constant := -16381;
IEEES_Machine_Mantissa  : constant := 24;
IEEEL_Machine_Mantissa  : constant := 53;
IEEEX_Machine_Mantissa  : constant := 64;
IEEES_Model_Emin        : constant := -125;
IEEEL_Model_Emin        : constant := -1021;
IEEEX_Model_Emin        : constant := -16381;
IEEES_Model_Mantissa    : constant := 24;
IEEEL_Model_Mantissa    : constant := 53;
IEEEX_Model_Mantissa    : constant := 64;
IEEES_Safe_Emax         : constant := 128;
IEEEL_Safe_Emax         : constant := 1024;
IEEEX_Safe_Emax         : constant := 16384;

-------------------------------
-- Universal Real Attributes --
-------------------------------

IEEES_Model_Epsilon     : constant := 2#1.0#E-23;
IEEEL_Model_Epsilon     : constant := 2#1.0#E-52;
IEEEX_Model_Epsilon     : constant := 2#1.0#E-63;
IEEES_Model_Small       : constant := 2#1.0#E-126;
IEEEL_Model_Small       : constant := 2#1.0#E-1022;
IEEEX_Model_Small       : constant := 2#1.0#E-16381;
IEEES_Safe_First        : constant := -16#0.FFFF_FF#E+32;
IEEEL_Safe_First        : constant := -16#0.FFFF_FFFF_FFFF_F8#E+256;
IEEEX_Safe_First        : constant := -16#0.FFFF_FFFF_FFFF_FFFF#E+4096;
IEEES_Safe_Large        : constant := 16#0.FFFF_FF#E+32;
IEEEL_Safe_Large        : constant := 16#0.FFFF_FFFF_FFFF_F8#E+256;
IEEEX_Safe_Large        : constant := 16#0.FFFF_FFFF_FFFF_FFFF#E+4096;
IEEES_Safe_Last         : constant := 16#0.FFFF_FF#E+32;
IEEEL_Safe_Last         : constant := 16#0.FFFF_FFFF_FFFF_F8#E+256;
IEEEX_Safe_Last         : constant := 16#0.FFFF_FFFF_FFFF_FFFF#E+4096;
IEEES_Safe_Small        : constant := 2#1.0#E-126;
IEEEL_Safe_Small        : constant := 2#1.0#E-1022;
IEEEX_Safe_Small        : constant := 2#1.0#E-16381;

----------------------
-- Typed Attributes --
----------------------

--  The attributes First and Last are typed attributes in Ada, and yield
--  values of the appropriate float type. However we still describe them
--  as universal real values in this file, since we are talking about the
--  target floating-point types, not the host floating-point types.

IEEES_First             : constant := -16#0.FFFF_FF#E+32;
IEEEL_First             : constant := -16#0.FFFF_FFFF_FFFF_F8#E+256;
IEEEX_First             : constant := -16#0.FFFF_FFFF_FFFF_FFFF#E+4096;
IEEES_Last              : constant := 16#0.FFFF_FF#E+32;
IEEEL_Last              : constant := 16#0.FFFF_FFFF_FFFF_F8#E+256;
IEEEX_Last              : constant := 16#0.FFFF_FFFF_FFFF_FFFF#E+4096;
```

## Common

一些关键常量的设定（Ada与C后端沟通的部分）

```c
#define BITS_PER_UNIT		32
#define BITS_PER_WORD 	    32
#define INT_TYPE_SIZE BITS_PER_WORD
#define LONG_TYPE_SIZE BITS_PER_WORD
#define LONG_LONG_TYPE_SIZE (BITS_PER_WORD * 2)
#define FLOAT_TYPE_SIZE BITS_PER_WORD
#define DOUBLE_TYPE_SIZE (BITS_PER_WORD * 2)
#define LONG_DOUBLE_TYPE_SIZE (BITS_PER_WORD * 2)
```
