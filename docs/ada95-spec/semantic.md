# 写在前面

该文档基于[ada95-rm]编写, 用于记录Ada95的语义层面定义

# Section 3: 声明

## 3.2 类型与子类型

### 3.2.1 类型声明

类型声明(type declaration)用于声明一个类型及其第一子类型(first subtype)

#### 语法

[syntax-3.2.1](./syntax.md#3.2.1)

#### 合法性规则

给定类型不得含有以给定类型本身为类型的子组件(subcomponent)

#### 静态语义

`defining_identifier`为该类型的第一子类型, 已知判别式部分定义了其判别式, 其余部分表明了其类型（视图）特征

类型的定义会隐式声明操作该类型的某些预定义运算符 [4.5](#4.5-运算符与表达式计算)

预定义类型在`Standard`库包中被定义, 该包在 [A.1](#A.1) 中描述

名称的使用：类型有时与第一子类型的称呼会混用, 即用类型T代指类型T的第一子类型

类型的一些术语定义:

- 命名类型(named type): 由类型声明声明的类型, 其具有一个或多个可命名的子类型
- 匿名类型(anonymous type): 在其他形式声明中包含的类型定义, 其没有可命名的子类型
- 完整类型(full type): 满足如下条件之一
  - 由完整类型声明声明(`full_type_declaration`)的命名类型
  - 作为声明该类型对象的一部分而定义的匿名类型
- 完整类型定义(full type definition): 定义完整类型的`type_definition`, `task_definition`, `protected_definition`或 `access_definition`

#### 动态语义

`full_type_declaration`的阐释(elaboration)包括完整的类型定义的阐释, 并且每次阐释都会创建一个不同的类型及其第一子类型

### 3.2.2 子类型声明

子类型声明(subtype_declaration)声明由子类型指示器(subtype_indication)定义的某个先前声明的类型的子类型

#### 语法

[syntax-3.2.1](./syntax.md#3.2.2)

#### 名称解析规则

`subtype_mark`应解析为一个子类型, 由`subtype_mark`确定的类型即为该`subtype_mark`所表示的子类型的类型

换句话说即所有子类型都指向唯一的类型

#### 动态语义

`subtype_declaration`的阐释包括对`subtype_indication`的阐释, 而`subtype_indication`的阐释会创建一个新的子类型, 若其不包含约束, 则新子类型具有与`subtype_mark`相同的约束

包含约束的`subtype_indication`的阐释过程如下：

- 首先阐释约束
- 随后检查约束是否与`subtype_mark`表示的子类型兼容（兼容性规则在约束的小节中给出）, 若不兼容, 则引发异常`Constraint_Error`

兼容：该约束与子类型的条件不产生矛盾

约束的使用限制：

- 标量约束：可以在受约束的情况下继续使用
- 复合约束：只有在未受约束时才能使用

# Section 4: 名称与表达式

## 4.5 运算符与表达式计算

### 4.9.1 静态匹配的约束与子类型

#### 静态语义

静态匹配(statically match)的语义是指两个相同成分的匹配:

- 约束的静态匹配: 满足如下任一条件
  1. 两者均为空约束(null constraints)
  2. 两者均为静态约束且具有相等的对应边界值或判别式值
  3. 两者均为非静态约束, 且由同一个 subtype_indication 的约束阐释(elaboration)产生, 或由同一个 discrete_subtype_definition 的范围求值(evaluation)产生
- 子类型的静态匹配: 两者具有静态匹配的约束
- 匿名访问子类型(anonymous access subtypes)的静态匹配: 两者所指定的子类型(designated subtypes)静态匹配
- 范围的静态匹配: 两者均由同一个范围求值产生, 或者两者均为静态且具有相等的对应边界

静态兼容(statically compatible):

- 如果一个约束静态匹配某标量子类型的约束, 或者两者均为静态且该约束与该子类型兼容, 则称该约束与该标量子类型静态兼容。
- 如果一个约束静态匹配访问子类型或复合子类型的约束, 或者该子类型是无约束的, 则称该约束与该访问或复合子类型静态兼容。
- 如果第一个子类型的约束与第二个子类型静态兼容, 则称该子类型与第二个子类型静态兼容。

# Section 6: 子程序

### 6.3.1 一致性规则

#### 静态语义

四种一致性: 子程序 profile 在多处给出时, 要求保持的一致性

1. 类型一致性: 两者参数与返回值数量一致, 且对应的类型相同, 对于访问参数, 对应的指定类型相同
2. 模式一致性: 两者类型一致的基础上, 对应的模式相同, 并且访问参数指定的子类型静态匹配
3. 子类型一致性: 两者模式一致的基础上, 对应的子类型静态匹配, 且相关的调用约定相同；此外泛型子程序没有子类型一致性
4. 完全一致性: 两者子类型一致的基础上, 对应的参数名称与默认表达式完全相同

表达式的完全一致：将每个运算符替换为等效的`function_call`后, 满足如下所有条件即一致

- 每个组成结构都对应与另一个中相同语法类别的实例, 但扩展名允许对应到直接名称或者不同的扩展名
- 每个不属于扩展名前缀部分的`direct_name`, `character_literal`与`selector_name`都与另一个中对应的`direct_name`, `character_literal`或`selector_name`表示相同的声明
- 第二条名称里的`attribute_designator`必须完全对应且相同
- 第二条名称里作为字面量的每个`primary`与另一个中对应的字面量具有相同的值

`known_discriminant_part`的完全一致：两者判别符数量一致, 并且相同位置的判别符名称, 静态匹配的子类型, 默认表达式完全一致

`discrete_subtype_definition`的完全一致：两者都是`subtype_indication`或者`range`，并且`subtype_mark`指向相同的子类型，且对应范围的`simple_expression`完全一致

#### 实现许可

实现可以将语言定义的库单元中声明的运算符声明为内置的。

### 6.3.2 子程序的内联展开

子程序可以在调用处进行内联展开

#### 语法

```Ada
pragma Inline(name, {, name});
```

#### 合法性规则

该编译指令应当用于一个或者多个可调用实体或者通用子程序

#### 静态语义

- 如果`pragma Inline`应用于一个可调用实体，则希望对该实体的所有调用进行内联展开
- 如果`pragma Inline`应用于一个通用子程序，则希望对该通用子程序所有实例的所有调用进行内联展开

#### 实现许可

实现可以自由选择是否遵守该编译指令的建议

# 本文档术语与英文对应

- 阐释: elaboration
- 声明: declaration
- 类型: type
- 子类型: subtype
- 一致性：conformant
- 类型一致性: type conformance
- 模式一致性: mode conformance
- 子类型一致性: subtype conformance
- 完全一致性: full conformance
- 扩展名：expanded name
- 直接名称：direct name
- 属性标识符: attribute designator
- 内置的：intrinsic
- profile: profile, 函数profile更接近于调用约定

# 引用文档

- [Ada 95 Reference Manual, ISO/IEC 8652:1995][ada95-rm]
- [syntax][syntax]

[ada95-rm]: https://www.adaic.org/ada-resources/standards/ada-95-documents/
[syntax]: ./syntax.md
