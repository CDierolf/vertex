# The Vertex language in v0.1

This guide shows the language as the compiler has it today. It is for people who already program in another language.

v0.1 is an early version, and the language is still very small: a program can calculate, but it cannot read input or print. Its only result is its exit status. A later version may change the language.

The [specification](../specification/language-v0.1.md) has all the rules. Where this guide and the specification differ, the specification is right, and the difference is a mistake to [report](https://github.com/CDierolf/vertex/issues).

The commands below assume that your shell finds `vertex`. The [README](../../README.md#try-it) says how to build it. Vertex runs on Linux on x86-64.

## A first program

*Specification: [4.4 Entry point](../specification/language-v0.1.md#44-entry-point), [5.3 Program exit](../specification/language-v0.1.md#53-program-exit)*

Save this as `answer.vtx`:

```vertex
fn main() -> i64 {
    return 42
}
```

Build it, run it, and ask the shell for the exit status:

```console
$ vertex build answer.vtx -o answer
$ ./answer
$ echo $?
42
```

Every program has a function `main` without parameters that returns an `i64`. What `main` returns becomes the exit status.

An exit status holds only 0 to 255. The system keeps the lowest 8 bits of the result: 256 becomes 0, 300 becomes 44, and -1 becomes 255. If you need to check a larger result, compare it inside the program and return 1 or 0.

`vertex check answer.vtx` only looks for errors and writes no file. Both commands are silent when all is well.

## Functions, variables and loops

*Specification: [3 Syntax](../specification/language-v0.1.md#3-syntax), [4.1 Names and scopes](../specification/language-v0.1.md#41-names-and-scopes)*

```vertex
// Adds the whole numbers from 1 to last.
fn sum_to(last: i64) -> i64 {
    let mut total = 0
    let mut i = 1
    while i <= last {
        total = total + i
        i = i + 1
    }
    return total
}

fn main() -> i64 {
    return sum_to(10)
}
```

```console
$ vertex build sum.vtx -o sum
$ ./sum
$ echo $?
55
```

- **Functions** name the type of every parameter and of the result. Every function returns a value, and it does so with `return`. The order of the functions in the file does not matter.
- **Variables** are declared with `let` and always get a value there. Only a `let mut` variable can change later. You can write the type, as in `let n: i64 = 10`, but you do not have to.
- **Parameters** cannot be changed. If you need to, copy one into a `let mut` variable of another name, as in `let mut rest = n`. The parameters belong to the same block as the body of the function, so `let mut n = n` there declares `n` twice.
- **`while`** is the only loop. There is no `for`, `break` or `continue`. A `return` inside the loop leaves the function.
- **Comments** begin with `//` and end with the line.

## Two types, and decisions

*Specification: [4.2 Types](../specification/language-v0.1.md#42-types), [4.3 Definite return](../specification/language-v0.1.md#43-definite-return)*

There are two types: `i64`, a signed 64-bit whole number, and `Bool`, which is `true` or `false`. Note the capital letter in `Bool`.

```vertex
fn is_prime(n: i64) -> Bool {
    if n < 2 {
        return false
    }
    let mut divisor = 2
    while divisor * divisor <= n {
        if n % divisor == 0 {
            return false
        }
        divisor = divisor + 1
    }
    return true
}

fn count_primes(below: i64) -> i64 {
    let mut count = 0
    let mut n = 0
    while n < below {
        if is_prime(n) {
            count = count + 1
        }
        n = n + 1
    }
    return count
}

fn main() -> i64 {
    return count_primes(100)
}
```

```console
$ vertex build primes.vtx -o primes
$ ./primes
$ echo $?
25
```

The condition of an `if` or a `while` must be a `Bool`. A number is not one: write `n != 0`, not `n`. Nothing is converted from one type to the other.

A choice between more than two cases uses `else if`:

```vertex
fn sign(n: i64) -> i64 {
    if n > 0 {
        return 1
    } else if n < 0 {
        return 2
    } else {
        return 3
    }
}

fn main() -> i64 {
    return sign(-5)
}
```

```console
$ vertex build sign.vtx -o sign
$ ./sign
$ echo $?
2
```

The compiler wants to see that a function always returns. For that it looks only at the shape of the code: an `if` counts when it has an `else` and every branch returns, and a `while` never counts, not even `while true`. When it is not satisfied, a `return` at the end of the function helps.

## Operators

*Specification: [2.3 Tokens](../specification/language-v0.1.md#23-tokens), [3 Syntax](../specification/language-v0.1.md#3-syntax), [4.2 Types](../specification/language-v0.1.md#42-types), [5.1 Evaluation](../specification/language-v0.1.md#51-evaluation)*

From the ones that bind least to the ones that bind most:

| Operators | Work on | Give |
| --- | --- | --- |
| `\|\|` | `Bool` | `Bool` |
| `&&` | `Bool` | `Bool` |
| `==` `!=` | two values of the same type | `Bool` |
| `<` `<=` `>` `>=` | `i64` | `Bool` |
| `+` `-` | `i64` | `i64` |
| `*` `/` `%` | `i64` | `i64` |
| `-` and `!` before a value | `-` on `i64`, `!` on `Bool` | the same type |

`&&` and `||` look at their right side only when they need it, so `n != 0 && 10 / n > 1` is safe when `n` is 0.

Numbers are written in decimal digits only: no `1_000`, no `0x10`, no `1.5`. The smallest `i64` is written `-9223372036854775807 - 1`.

## Line breaks and names

*Specification: [2.3 Tokens](../specification/language-v0.1.md#23-tokens), [2.4 Statement terminators](../specification/language-v0.1.md#24-statement-terminators), [4.1 Names and scopes](../specification/language-v0.1.md#41-names-and-scopes)*

A statement ends with its line. A semicolon does the same, so both styles work. Two things follow from it:

- The `{` of a function, `if` or `while` stands on the same line as what comes before it.
- A long calculation goes on to the next line after an operator, or anywhere inside parentheses. Outside parentheses, a new line cannot begin with the operator.

```vertex
fn main() -> i64 {
    let a = 1 +
        2
    let b = (3
        + 4)
    return a * b
}
```

```console
$ vertex build lines.vtx -o lines
$ ./lines
$ echo $?
21
```

Names are made of the letters `a` to `z` and `A` to `Z`, digits and `_`, and do not begin with a digit. The words of the language, such as `while` and `Bool`, are not names, and neither is `_` alone. A name can be declared once in each block. An inner block may use the name again for a variable of its own.

## When the compiler refuses a program

*Specification: [6.2 Diagnostics](../specification/language-v0.1.md#62-diagnostics)*

This program forgets `mut`, and uses a number as a condition:

```vertex
fn main() -> i64 {
    let total = 0
    total = total + 1
    if total {
        return 1
    }
    return 0
}
```

```console
$ vertex check broken.vtx
broken.vtx:3:5: error[immutable-assignment]: cannot assign to total
broken.vtx:4:8: error[type-mismatch]: expected Bool, found i64
$ echo $?
1
```

Each error is one line with the file, the line, the column, the kind of error and a message. The column counts bytes, starting at 1. After 100 errors, a last line says how many more there are.

The compiler checks the characters first, then the grammar, then names and types, and it stops after the first of these that finds an error. It also stops at the first error in the grammar. So when one error is gone, others can appear that were there before.

There are no warnings. An unused variable is not reported, and neither is a statement after a `return`. An error in such a statement is still an error.

## While a program runs

*Specification: [5 Dynamic semantics](../specification/language-v0.1.md#5-dynamic-semantics)*

**Arithmetic wraps around.** `+`, `-` and `*` that leave the range of `i64` go on at its other end, without a message. 9223372036854775807 + 1 is the smallest `i64`.

**Division** drops the fraction: `-7 / 2` is -3, and `-7 % 2` is -1. A division by zero ends the program with status 70 and a message, and so does `%` by zero:

```vertex
fn main() -> i64 {
    let zero = 0
    return 1 / zero
}
```

```console
$ vertex build divide.vtx -o divide
$ ./divide
vertex: trap: division by zero
$ echo $?
70
```

The smallest `i64` divided by -1 ends the same way, with the message `vertex: trap: integer overflow in division`.

**Recursion** works, but each call that has not returned yet uses some of the stack, and the stack is limited. v0.1 does not check for its end, and the specification does not define what happens there ([section 5.4](../specification/language-v0.1.md#54-stack-exhaustion)). On Linux it is usually a SIGSEGV that ends the process: the shell reports a segmentation fault, and Vertex says nothing. If that happens, look for a recursion that does not end or goes very deep, and use a `while` loop instead.

## If you come from another language

| You would write | In v0.1 |
| --- | --- |
| `bool` | `Bool` |
| `int`, `i32`, `float` | `i64`; there are no fractions |
| `func`, `def` | `fn`, with a type for each parameter and for the result |
| `fn main() {` | `fn main() -> i64 {` |
| `x := 1`, `var x = 1`, `x = 1` for a new variable | `let x = 1`, or `let mut x = 1` if it changes |
| `i += 1`, `i++` | `i = i + 1` |
| `for i in 0..10 { }` | `let mut i = 0`, then `while i < 10 { }` with `i = i + 1` in it |
| `break` | a `return`, or a `Bool` in the condition of the loop |
| `elif` | `else if` |
| `and`, `or`, `not` | `&&`, `\|\|`, `!` |
| `True`, `False` | `true`, `false` |
| `# comment`, `/* comment */` | `// comment` |
| a last line `total` that gives the result (Rust) | `return total` |
| `let m = if a > b { a } else { b }` (Rust) | `let mut m = b`, then `if a > b { m = a }` |
| a second `let x` in the same block (Rust) | another name |

Some habits give no error, only another result:

- **`n // 2` is not a division.** `//` begins a comment, so `let half = n // 2` is `let half = n`. Write `n / 2`.
- **`7 / 2` is 3**, a whole number. In Python it is 3.5.
- **Division of negative numbers** goes towards zero. Python's `//` and `%` round down: `-7 // 2` is -4 there and `-7 % 2` is 1. In v0.1, `-7 / 2` is -3 and `-7 % 2` is -1.
- **Whole numbers wrap around.** In Python they grow as far as needed, and a debug build in Rust stops. In v0.1 the `factorial(21)` of the [README](../../README.md#a-first-look) is a negative number, without a message.

## What does not exist yet

*Specification: [1 Scope](../specification/language-v0.1.md#1-scope), [2.1 Source text](../specification/language-v0.1.md#21-source-text), [3.2 Nesting limit](../specification/language-v0.1.md#32-nesting-limit)*

v0.1 has no strings and no input or output, and also no arrays, structures, fractions, memory allocation, modules, packages, standard library or calls to other libraries. A program is one source file, and a file holds only functions: there are no constants or variables outside them. None of this can be switched on.

There are two limits. A source file has at most 16 MiB, and blocks and expressions are nested at most 128 deep. A chain of 128 `+` without parentheses is too deep as well, since each `+` adds a level.

The [roadmap](../../ROADMAP.md) says what is planned for which version. Plans are not promises, and nothing there works before it is released.

## The two commands

*Specification: [6.1 Commands](../specification/language-v0.1.md#61-commands), [6.3 Compiler exit status](../specification/language-v0.1.md#63-compiler-exit-status)*

| Command | What it does |
| --- | --- |
| `vertex check FILE` | looks for errors and writes no file |
| `vertex build FILE -o OUTPUT` | does the same, then writes the executable |

The words must come in this order. `vertex --help` shows both forms.

| Status of `vertex` | Meaning |
| --- | --- |
| 0 | everything worked |
| 1 | your program has an error, and the message says where |
| 2 | the command line is wrong, or a file could not be read or written |
| 3 | a defect in `vertex` |

Please [report](https://github.com/CDierolf/vertex/issues) a status 3, and any program that does something other than the specification says. Add the source, the command, what you expected and what you got. v0.1 has no `--version`, so add the output of `sha256sum` for your `vertex` file instead. It shows which build you have.
