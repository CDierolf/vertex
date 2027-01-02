# Linking `vertex` again with a changed C library

The executable `vertex` holds code of the GNU C Library (glibc), which is under the GNU Lesser General Public License, version 2.1 or later. You may change that library and link the executable with it again, for your own use, and debug the result. Vertex's own terms (MIT) forbid none of it.

What you need are files of the same release, which is at <https://github.com/CDierolf/vertex/releases>. The names here are those of version 0.1.0; in another release its own version stands in their place:

| File | What it is |
| --- | --- |
| `glibc_*.dsc`, `glibc_*.orig.tar.xz`, `glibc_*.orig.tar.xz.asc`, `glibc_*.debian.tar.xz` | glibc's source as it was built into the executable. The last file has all of Ubuntu's patches and the rules of its build |
| `vertex-v0.1.0-link-inputs.tar.xz` | All that the linker read: Vertex's own object files, Rust's library, GCC's runtime files, glibc's `libc.a`, and the words the linker was started with (`response.txt`) |
| `vertex-v0.1.0-source.tar.gz` | Vertex's source, with the recipe of the build |
| `vertex-v0.1.0-gcc-source.tar` | The source of GCC, whose runtime files are among the inputs of the link. Neither way below needs it |
| `SHA256SUMS` | The SHA-256 of each of these files |

`components.txt` beside this file names the version of glibc and of all the rest.

There are two ways. The first needs a C toolchain and nothing else. The second builds Vertex again from its source, and needs Rust too. Both need Linux on x86-64, and both run files from the release: check them first. Run each block of commands in the directory that you downloaded the files into.

## The files are the ones on the list

```sh
listed() (
  want=$(awk -v name="$1" 'substr($0, 65) == "  " name { print substr($0, 1, 64) }' SHA256SUMS)
  have=$(sha256sum < "$1" | cut -c1-64)
  if [ -n "$want" ] && [ "$have" = "$want" ]; then echo "$1: OK"; else echo "$1: FAILED"; false; fi
)
LC_ALL=C sha256sum --check --strict --ignore-missing SHA256SUMS
```

Every file that you downloaded must be named, with `OK`. That shows that the files belong together. A file that is not there is passed over without a word. If one is not named, or its line ends in something else, go no further. Who made the files, only the signature on the list shows: `VERIFY.md` beside this file has the command. The `sha256sum` of BusyBox does not know `--ignore-missing`, and fails. There the blocks below, which do without it, are the check.

Each block below looks once more at the file that it unpacks, with `listed`, and the first line that you see must be that file's, with `OK`. When the file is another one or is not there, or the list has no line for it, or two, the block stops, and nothing is unpacked. In a new shell, run the commands above first: they say what `listed` is.

## From the inputs of the link

This way needs the changed library and `ld`, the linker of every C toolchain on Linux (GNU binutils). It compiles nothing, and needs no Rust and none of Vertex's source.

```sh
listed vertex-v0.1.0-link-inputs.tar.xz &&
tar -xf vertex-v0.1.0-link-inputs.tar.xz &&
cd vertex-v0.1.0-link-inputs &&
cp /path/to/your/libc.a usr/lib/x86_64-linux-gnu/libc.a &&
grep -v -e '^--chroot' -e '^-plugin' response.txt > gnu.txt &&
ld --sysroot="$PWD" @gnu.txt &&
./vertex check your-program.vtx
```

- `ld` warns that `getaddrinfo` and `getpwuid_r` need shared libraries when the program runs. They come from Rust's library, and `vertex` uses neither.
- The `grep` leaves out the words in `response.txt` that only the release's own linker knows, or that name a plugin of the machine the release was built on. `--sysroot` says in the place of one of them that all paths are below this directory.
- The result works as the released executable does, but is not the same file: another linker made it. The next section has the release's own.

## The same file, with the release's own linker

The release was linked with LLD, in the build that comes with Rust 1.100.1 (`version.txt` names it; the section after this one has that Rust's archive and its SHA-256). It is at `$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld/ld.lld`. With that directory on `PATH`:

```sh
listed vertex-v0.1.0-link-inputs.tar.xz &&
tar -xf vertex-v0.1.0-link-inputs.tar.xz &&
cd vertex-v0.1.0-link-inputs &&
cp /path/to/your/libc.a usr/lib/x86_64-linux-gnu/libc.a &&
ld.lld @response.txt &&
./vertex check your-program.vtx
```

Without the line with `cp`, the result is the released executable, byte for byte. Each release candidate is checked for that.

With either linker:

- If you change more of glibc than `libc.a`, or build another version of it, replace its other files in that directory too: `rcrt1.o`, `crti.o`, `crtn.o`, `libm.a` with the archives that it names, and `libpthread.a`, `libdl.a`, `librt.a` and `libutil.a`.
- `libm.a` is a text that names two archives by their full paths. After a `make install` these can be in `/usr/lib64`, as `/usr/lib64/libm-2.43.a` and `/usr/lib64/libmvec.a`. Then put both into `usr/lib64` of that directory: the linker looks for every path below it, and stops when one is not there.

## From Vertex's source

This way needs Rust 1.100.1, `gcc`, `binutils` and Git. `rustup toolchain install 1.100.1 --profile minimal` installs that Rust. Rust's own list of that version also names one archive with the compiler, Cargo and the library:

| Archive | SHA-256 |
| --- | --- |
| <https://static.rust-lang.org/dist/2026-11-27/rust-1.100.1-x86_64-unknown-linux-gnu.tar.xz> | `cf0d1dc00dbccc0bc63ec0bdb3da8bafe3e969cb3fbfa36dc5e6205467a50fea` |

Only the way with `rustup` was tried. Write two full paths into the first two lines:

- `G` is the directory that holds your glibc, installed there with `make install DESTDIR=$G` after a configuration with `--prefix=/usr`.
- `L` is the directory in it where its `libc.a` is. `make install` puts it into `usr/lib64` by itself. In Ubuntu's own packages it is in `usr/lib/x86_64-linux-gnu`.

```sh
G=/path/to/your/glibc
L=$G/usr/lib64
listed vertex-v0.1.0-source.tar.gz &&
tar -xf vertex-v0.1.0-source.tar.gz &&
cd vertex-v0.1.0 &&
git init -q && git add -A &&
git -c user.name=me -c user.email=me@localhost commit -q --allow-empty -m source &&
mkdir -p ../relink &&
cat > ../relink/cc <<END &&
#!/bin/sh
exec /usr/bin/cc -B$L/ -Wl,--sysroot=$G "\$@"
END
chmod +x ../relink/cc &&
ls "$L/libc.a" &&
PATH=$PWD/../relink:$PATH RUSTUP_TOOLCHAIN=1.100.1 orchestration/release-build.sh
```

- The line with `ls` stops it when your `libc.a` is not where `L` says, and nothing is built. Without that look, the compiler would take your system's own library, and the build would succeed.
- The recipe prints the path of the new executable, and, on the line `C library:`, the `libc.a` it was linked with. That must be yours.
- The recipe asks Git which files are the source's, and stops where there is no commit. So the lines with `git` make one; its name does not reach the executable.

## Building glibc from its source

`dpkg-source`, from the package `dpkg-dev`, unpacks the source and applies the patches:

```sh
listed glibc_*.dsc && dpkg-source -x glibc_*.dsc
```

The file `glibc_*.dsc` has the SHA-256 of the others, and `dpkg-source` unpacks nothing when one of them is another file. How to build it is in its files `INSTALL` and `debian/rules`. On 31 December 2026 three Claude agents of this project followed this page as it was then. Each made glibc print something else, and the new `vertex` printed it:

- a `libc.a` with one changed member, both ways;
- a whole glibc 2.43 built from the source files of a release candidate, both ways, by two of them;
- glibc 2.39-0ubuntu8.14, the version on Ubuntu 24.04, built from its source files, the first way.
