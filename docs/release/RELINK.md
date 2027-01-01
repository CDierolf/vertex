# Linking `vertex` again with a changed C library

The executable `vertex` holds code of the GNU C Library (glibc), which is under the GNU Lesser General Public License, version 2.1 or later. You may change that library and link the executable with it again, for your own use, and debug the result. Vertex's own terms (MIT) forbid none of it.

What you need are files of the same release, which is at <https://github.com/CDierolf/vertex/releases>. The names here are those of version 0.1.0; in another release its own version stands in their place:

| File | What it is |
| --- | --- |
| `glibc_*.dsc`, `glibc_*.orig.tar.xz`, `glibc_*.orig.tar.xz.asc`, `glibc_*.debian.tar.xz` | glibc's source as it was built into the executable. The last file has all of Ubuntu's patches and the rules of its build |
| `vertex-v0.1.0-link-inputs.tar.xz` | All that the linker read: Vertex's own object files, Rust's library, GCC's runtime files, glibc's `libc.a`, and the words the linker was started with (`response.txt`) |
| `vertex-v0.1.0-source.tar.gz` | Vertex's source, with the recipe of the build |
| `SHA256SUMS` | The SHA-256 of each of these files |

`components.txt` beside this file names the version of glibc and of all the rest.

There are two ways. Both need Linux on x86-64, and both run files from the release: check them first.

## The files are the ones on the list

```sh
sha256sum --check --strict --ignore-missing SHA256SUMS
```

Every file that you downloaded must be named, with `OK`. That shows that the files belong together. Who made them, only the signature on the list shows: `VERIFY.md` beside this file has the command.

## From the inputs of the link

This way needs the changed library and LLD, the linker, and none of Vertex's source. It compiles nothing. The only LLD it was tried with comes with the Rust toolchain.

```sh
tar -xf vertex-v0.1.0-link-inputs.tar.xz
cd vertex-v0.1.0-link-inputs
cp /path/to/your/libc.a usr/lib/x86_64-linux-gnu/libc.a
ld.lld @response.txt
./vertex check your-program.vtx
```

- `ld.lld` is LLD. The release was linked with the one that comes with Rust 1.100.1 (`version.txt` names it), and that is the one these commands were tried with. It is at `$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld/ld.lld`.
- Without the `cp`, the result is the released executable, byte for byte. Each release candidate is checked for that.
- If you change more of glibc than `libc.a`, or build another version of it, replace its other files in that directory too: `rcrt1.o`, `crti.o`, `crtn.o`, `libm.a` with the archives that it names, and `libpthread.a`, `libdl.a`, `librt.a` and `libutil.a`.
- `libm.a` is a text that names two archives by their full paths. After a `make install` these can be in `/usr/lib64`, as `/usr/lib64/libm-2.43.a` and `/usr/lib64/libmvec.a`. Then put both into `usr/lib64` of that directory: the linker looks for every path below it, and stops when one is not there.

## From Vertex's source

This way needs Rust 1.100.1, `gcc`, `binutils` and Git. Write two full paths into the first two lines:

- `G` is the directory that holds your glibc, installed there with `make install DESTDIR=$G` after a configuration with `--prefix=/usr`.
- `L` is the directory in it where its `libc.a` is. `make install` puts it into `usr/lib64` by itself. In Ubuntu's own packages it is in `usr/lib/x86_64-linux-gnu`.

```sh
G=/path/to/your/glibc
L=$G/usr/lib64
tar -xf vertex-v0.1.0-source.tar.gz
cd vertex-v0.1.0
git init -q && git add -A && git -c user.name=me -c user.email=me@localhost commit -q -m source
mkdir ../relink
cat > ../relink/cc <<END
#!/bin/sh
exec /usr/bin/cc -B$L/ -Wl,--sysroot=$G "\$@"
END
chmod +x ../relink/cc
ls "$L/libc.a" && PATH=$PWD/../relink:$PATH RUSTUP_TOOLCHAIN=1.100.1 orchestration/release-build.sh
```

- The last line builds nothing when your `libc.a` is not where `L` says. Without that look, the compiler would take your system's own library, and the build would succeed.
- The recipe prints the path of the new executable, and, on the line `C library:`, the `libc.a` it was linked with. That must be yours.
- The recipe asks Git which files are the source's, and stops where there is no commit. So the line with `git` makes one; its name does not reach the executable.

## Building glibc from its source

`dpkg-source -x glibc_*.dsc` (from the package `dpkg-dev`) unpacks the source and applies the patches. How to build it is in its files `INSTALL` and `debian/rules`. On 31 December 2026 three Claude agents of this project followed this page as it was then. Each changed one of glibc's messages, and the new `vertex` printed the changed one:

- a `libc.a` with one changed member, both ways;
- a whole glibc 2.43 built from the source files of a release candidate, both ways, by two of them;
- glibc 2.39-0ubuntu8.14, the version on Ubuntu 24.04, built from its source files, the first way.
