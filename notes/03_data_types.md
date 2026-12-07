
# About Data Types in Rust.

Rust has two primarly data types: scalar and compound.

## Scalar

Represents a single value.

It has four primary types:
- [integers](#integers)
- floating-point numbers
- booleans
- characters.

### Integers

Rust integers define bit lenght for integers and if they are signed and unsigned.

| Lenght | Signed | Value Range | Usigned | Value Range |
|---|---|---|---|---|
| 8-bit | `i8` | -128 ~ 127 | `u8` | 0 ~ 255 |
| 16-bit | `i16` | -32.768 ~ 32.767 | `u16` | 0 ~ 65.535 |
| 32-bit | `i32` | -2.147.483.648 ~ 2.147.483.647 | `u32` | 0 ~ 4.294.967.295 |
| 64-bit | `i64` | -9.223.372.036.854.775.808 ~ 9.223.372.036.854.775.807| `u64` | 0 ~ 18.446.744.073.709.551.615|
| 128-bit | `i128` | -170.141.183.460.469.231.731.687.303.715.884.105.728 ~ 170.141.183.460.469.231.731.687.303.715.884.105.727 | `u128` | 0 ~ 340.282.366.920.938.463.463.374.607.431.768.211.455 |
| Architecture-dependent | `isize` | - | `usize` | - |

> For n being the number of bits a variant uses:
>
> Signed variants store numbers from  −(2<sup>n - 1</sup>) to 2<sup>n - 1</sup> − 1 inclusive.
>
> Unsigned variants store numbers from 0 to 2<sup>n</sup> -1


Also, Rust allows writing number literals as described in the table bellow. They can use `_` as a visual separator to make the number easier to read.

e.g. `1_000` will have the same value of `1000`.

| Number literals | Example |
|---|---|
| Decimal | `98_222` |
| Hex | `0xff` |
| Octal | `0o77` |
| Binary | `0b1111_0000` |
| Byte (`u8` only) | `b'A'` |

### Float-points

Rust have only two types for floating points, as they are all signed: `f32` and `f64`.

| Lenght | Floating Point |
|---|---|
| 32-bit | `f32` |
| 64-bit | `f64` |

> Floating-point numbers are represented according to the IEEE-754 standard



