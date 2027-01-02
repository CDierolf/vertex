# Vertex v{{version}}

`vertex` compiles programs written in the Vertex language into executables for Linux on x86-64. It needs no other compiler, assembler or linker, and the programs it builds need no libraries.

**This is an early version.** The language is still very small: a program can calculate, but it cannot read input or print. Its only result is its exit status. A later version may change the language.

`vertex` contains the GNU C Library. That library and its use are covered by the GNU Lesser General Public License, version 2.1 or later. Other parts have terms of their own. You may change that library and link `vertex` with it again: [licences and sources](#licences-and-sources).

A version that ends in `-rc.` and a number is a trial of how releases are made. Use the version without that ending as soon as there is one.

## Try it

First [check your download](#check-your-download). The commands there unpack it too. If one of them fails, go no further. When all is well:

```sh
cd vertex-v{{version}}-x86_64-linux &&
if [ "$(sha256sum < vertex | cut -c1-64)" = {{executable.sha256}} ]
then echo "vertex: OK"; else echo "vertex: FAILED"; false; fi &&
./vertex --help
```

The first line that you see must be `vertex: OK`. If it is not, go no further: `vertex` was not run.

Save this as `factorial.vtx`:

```text
fn factorial(n: i64) -> i64 {
    if n <= 1 {
        return 1
    }
    return n * factorial(n - 1)
}

fn main() -> i64 {
    return factorial(5)
}
```

```sh
if [ "$(sha256sum < vertex | cut -c1-64)" = {{executable.sha256}} ]
then echo "vertex: OK"; else echo "vertex: FAILED"; false; fi &&
./vertex build factorial.vtx -o factorial &&
./factorial
echo $?
```

The first line is `vertex: OK` once more, and the last one is `120`. If the first is another one, go no further: nothing was run.

`vertex check factorial.vtx` only looks for errors and writes no file. `vertex` itself ends with one of these statuses:

| Status | Meaning |
| --- | --- |
| 0 | Everything worked |
| 1 | Your program has an error. The message names the file, line and column |
| 2 | The command line is wrong, or a file could not be read or written |
| 3 | A defect in `vertex`. Please [report it](https://github.com/CDierolf/vertex/issues) |

## What v0.1 can do

- Functions with parameters, and recursion
- Two types: `i64`, a signed 64-bit integer, and `Bool`
- `let` and `let mut` variables, `if`, `else` and `while`
- Arithmetic, comparisons, and `&&`, `||` and `!`
- Integer arithmetic that wraps around, and a division by zero that ends the program with status 70 and a message

The [specification](https://github.com/CDierolf/vertex/blob/v{{version}}/docs/specification/language-v0.1.md) has all the rules.

## What v0.1 cannot do

- No input, output, files, network or command-line arguments for your programs
- No strings, arrays, structures, floating-point numbers or memory allocation
- No modules: a program is one source file. No standard library, and no calls to other libraries
- An exit status holds only 0 to 255. A `main` that returns 256 gives 0
- No target but Linux on x86-64

A source file may have at most 16 MiB, and blocks and expressions may be nested at most 128 deep. A later version may raise these two limits and will not lower them. Nothing else is promised about later versions.

## Check your download

Download `SHA256SUMS`, `SHA256SUMS.sigstore.json`, `provenance.sigstore.json` and `manifest.json` along with the archive. [VERIFY.md](https://github.com/CDierolf/vertex/blob/v{{version}}/docs/release/VERIFY.md) has the commands. They show that the files belong together, that this project's release workflow signed them, and from which commit the executable was built.

The executable `vertex` in the archive has {{executable.bytes}} bytes and this SHA-256:

```text
{{executable.sha256}}
```

## How far Linux on x86-64 is tested

Linux on x86-64 is **Tier 1 (provisional)**. Two things are still missing for Tier 1 without that word: a second machine that builds the same file, byte for byte, and a lasting place for the records of all test runs. [RFC-0004](https://github.com/CDierolf/vertex/blob/v{{version}}/docs/rfcs/0004-target-independence.md) says what the tiers mean.

This is the record for this release. The tests ran on the executable that you download, not on another build of it.

| | |
| --- | --- |
| Target | Linux on x86-64 |
| Commit | `{{commit}}` |
| Built on | {{host.os}}, Linux {{host.kernel}}, {{host.cpu}} |
| Tested on | the same machine |
| How it ran | {{host.execution}} |
| Conformance tests | {{conformance.fixtures.ran}} run, {{conformance.fixtures.passed}} passed, {{conformance.fixtures.failed}} failed, {{conformance.fixtures.skipped}} skipped |
| Programs with two errors, counted apart | {{conformance.two_errors.ran}} run, {{conformance.two_errors.passed}} passed, {{conformance.two_errors.failed}} failed, {{conformance.two_errors.skipped}} skipped |
| Executable | SHA-256 `{{executable.sha256}}` |
| Date | {{conformance.date}} |
| Compiler and linker | {{toolchain.rustc}}; {{toolchain.linker}} |

`conformance.log` lists every test, and `manifest.json` has this record in a form for programs.

### Protection of memory

`vertex` builds programs in which no part of memory is both writable and executable, and whose stack is not executable. Not every test of this exists yet:

| Test | In this release |
| --- | --- |
| The file of each program that the conformance tests build is read for these two properties | Yes |
| Files made wrong on purpose, one with writable code and one with an executable stack, are refused | Yes |
| The memory of a running program is looked at | **Not yet** |
| The executable `vertex` itself is read for the same two properties | Yes |

## Known limitations

**Programs that you build**

- A program that uses up its stack is usually ended by the system with a segmentation fault. The language does not define what happens then. Deep recursion does it, and **the longer a function is, the fewer calls deep it can go**: each value that it works out has a place of its own on the stack. `ulimit -s` sets how large the stack may become, in the shell that starts the program.
- The message of a failed division does not say where in the source it happened.

**The command `vertex`**

- A source file near the limit of 16 MiB can need 6 to 9 GiB of memory. If memory runs out, `vertex` aborts.
- A sandbox that filters system calls can end `vertex` with a signal, where you would expect one of the statuses above. A shell then shows 134, 137 or 159. A filter that refuses `poll` with an error such as `EPERM` does this at every start.
- `vertex` can also end with 134 or 159 where `/dev/null` cannot be opened and standard input, output or error is closed. It takes one thing more: such a filter, a limit of at most 2 open files, or a system that has run out of open files.
- After a signal has ended `vertex build`, a temporary file named `.vertex-….tmp` can remain beside the output.
- With added privileges, such as a file capability, `vertex` treats closed standard streams and `/dev/null` in a way of its own. Read the full list before you run it like that.
- Libraries named in `LD_PRELOAD` or `LD_AUDIT` are not loaded.

The [full list](https://github.com/CDierolf/vertex/blob/v{{version}}/docs/handoffs/VTX-011-conformance.md#every-limitation-and-every-departure-v01-would-ship-with) has each case with its record. It also names those that depart from the specification.

## The C library inside `vertex`

`vertex` contains the GNU C Library, from Ubuntu's package {{c_library.package}} {{c_library.version}}. **A security fix in that library reaches you only with a new release of `vertex`**, not with your system's updates. The programs that you build do not contain it.

{{open_entries}}

## Licences and sources

Vertex is under the [MIT License](https://github.com/CDierolf/vertex/blob/v{{version}}/LICENSE). The executable also contains the C library, GCC's runtime files and Rust's standard library, which have terms of their own. `NOTICE` in the archive lists them, with their texts beside it.

You may change the C library and link `vertex` with it again. `RELINK.md` in the archive says how. These files of the release are for that:

| File | What it is |
| --- | --- |
| The files whose names begin with `glibc_` | The library's source, version {{c_library.source_version}}. The one that ends in `.debian.tar.xz` has Ubuntu's patches |
| `{{link_inputs.file}}` | Everything that the linker read |
| `{{source.file}}` | Vertex's source at the commit above |

What the linker read has four files of GCC in it as they are. So GCC's source and the texts are beside it:

| File | What it is |
| --- | --- |
| `{{gcc_source.file}}` | GCC's source: all files of Ubuntu's source package {{gcc.source}} {{gcc.source_version}}, unchanged |
| `NOTICE` | The notices, as in the archive |
| The files whose names begin with `licenses-` | The licence texts of the C library and of GCC's files |

All of these files are offered for as long as `vertex` itself is, in the same release.

`SHA256SUMS` has the SHA-256 of every one of them.
