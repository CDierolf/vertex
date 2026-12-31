# Linking `vertex` again with a changed C library

The executable `vertex` holds code of the GNU C Library (glibc), which is under the GNU Lesser General Public License, version 2.1 or later. You may change that library and link the executable with it again, for your own use, and debug the result. Vertex's own terms (MIT) forbid none of it.

What you need are files of the same release. The names here are those of version 0.1.0; in another release its own version stands in their place:

| File | What it is |
| --- | --- |
| `glibc_*.dsc`, `glibc_*.orig.tar.xz`, `glibc_*.orig.tar.xz.asc`, `glibc_*.debian.tar.xz` | glibc's source as it was built into the executable. The last file has all of Ubuntu's patches and the rules of its build |
| `vertex-v0.1.0-link-inputs.tar.xz` | All that the linker read: Vertex's own object files, Rust's library, GCC's runtime files, glibc's `libc.a`, and the words the linker was started with (`response.txt`) |
| `vertex-v0.1.0-source.tar.gz` | Vertex's source, with the recipe of the build |

`components.txt` beside this file names the version of glibc and of all the rest.

There are two ways. Both need Linux on x86-64.

## From the inputs of the link

This way needs no Rust compiler and none of Vertex's source: only the changed library and LLD, the linker.

```sh
tar -xf vertex-v0.1.0-link-inputs.tar.xz
cd vertex-v0.1.0-link-inputs
cp /path/to/your/libc.a usr/lib/x86_64-linux-gnu/libc.a
ld.lld @response.txt
./vertex check your-program.vtx
```

- `ld.lld` is LLD. The release was linked with the one that comes with Rust 1.100.1 (`version.txt` names it), and these commands were tried with that one alone. It is at `$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld/ld.lld`.
- Without the `cp`, the result is the released executable, byte for byte. Each release candidate is checked for that.
- If you change more of glibc than `libc.a`, or build another version of it, replace its other files in that directory too: `rcrt1.o`, `crti.o`, `crtn.o`, `libm.a` with the archives that it names, and `libpthread.a`, `libdl.a`, `librt.a` and `libutil.a`.

## From Vertex's source

This way needs Rust 1.100.1, `gcc`, `binutils` and Git. `G` is the full path of the directory that holds your glibc, installed there with `make install DESTDIR=$G` after a configuration with `--prefix=/usr`.

```sh
tar -xf vertex-v0.1.0-source.tar.gz
cd vertex-v0.1.0
git init -q && git add -A && git -c user.name=me -c user.email=me@localhost commit -q -m source
mkdir ../relink
cat > ../relink/cc <<END
#!/bin/sh
exec /usr/bin/cc -B$G/usr/lib/x86_64-linux-gnu/ -Wl,--sysroot=$G "\$@"
END
chmod +x ../relink/cc
PATH=$PWD/../relink:$PATH RUSTUP_TOOLCHAIN=1.100.1 orchestration/release-build.sh
```

- The recipe prints the path of the new executable, and, on the line `C library:`, the `libc.a` it was linked with. That must be yours.
- If your glibc is installed in `lib64`, write that in place of `lib/x86_64-linux-gnu`.
- The recipe asks Git which files are the source's, and stops where there is no commit. So the third line makes one; its name does not reach the executable.

## Building glibc from its source

`dpkg-source -x glibc_*.dsc` (from the package `dpkg-dev`) unpacks the source and applies the patches. How to build it is in its files `INSTALL` and `debian/rules`. Nobody has tried a glibc built from these files for this page: what was tried is a `libc.a` with one changed member, and glibc's packages of another version.
