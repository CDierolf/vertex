#!/bin/sh
# Builds the official `vertex` command, and nothing else: linked statically,
# and entered at `vertex_entry`, the entry point that ADR-0017 adds to
# tools/cli/xfsz/src/lib.rs, so that a start in secure-execution mode with a
# standard descriptor closed gives a status and not SIGSEGV (issue #78).
# This is ADR-0015's option A, condition 2: one documented recipe that
# orchestration/checks.sh and CI both run. A plain `cargo build` gives the
# ordinary command, linked dynamically and without the entry, and nothing in
# that file says so. Build what is released with this script.
#
#   orchestration/release-build.sh [release|debug]
#       Builds it (the release profile, unless `debug` is said), checks the
#       file as --check does, and prints what identifies it on standard
#       output, one `name: value` to a line: the executable's path and
#       SHA-256, the revision, the profile, the toolchain, the linker, the C
#       library linked into it and the flags. Cargo's messages go to
#       standard error. It first removes what earlier builds left for that
#       target and profile, and so compiles every crate each time.
#   orchestration/release-build.sh --check FILE
#       Says whether FILE is that command by what the file itself shows: an
#       executable for x86-64 with no program interpreter and no shared
#       library, whose entry address is that of the one function
#       `vertex_entry` in its symbol table. It builds and starts nothing, so
#       another script can call it on any file. A stripped file is refused.
#   orchestration/release-build.sh --test FILE
#       Runs the tests of the command against FILE, a start in
#       secure-execution mode among them, and fails unless every test that
#       starts the command says that FILE is what it started, and FILE has
#       the same SHA-256 afterwards. It compiles them each time, into
#       target/tested/, where it first removes what earlier runs compiled. So
#       it refuses a FILE that lies there.
#   orchestration/release-build.sh --lint
#       Runs clippy on the static build, since the ordinary build leaves the
#       entry out. It first removes what `debug` and earlier lints left.
#   orchestration/release-build.sh --revision [LINE]
#       Prints the line that names the revision, as a build does, and how many
#       files here are not as that revision has them. It builds nothing. LINE
#       is what it printed before the files here were used: where there were
#       changes then and are none now, it is printed again, and where the
#       commit is another now, that is a failure.
#
# Exit status: 0; 1 when a build, a check or a test fails; 64 for usage.
#
# The flags are given here and nowhere else. No Cargo configuration and no
# build script holds them, because ADR-0011's X3 (item 3) refuses both in
# this repository. They are given for the command alone: with `-e` for the
# whole workspace, every test binary that does not link the entry's crate
# has entry address 0 and ends by SIGSEGV (ADR-0015, V8a).
#
# --target gives the build a directory of its own,
# target/x86_64-unknown-linux-gnu/, without moving target/ itself: a changed
# CARGO_TARGET_DIR would build where orchestration/check_before_cargo.sh
# does not look (ADR-0011, X3 with pull request #66's amendment). For the
# same reason that script runs first, here too.
#
# It runs what the repository builds, so outside CI run it with limits:
#     orchestration/capped orchestration/release-build.sh
set -u
LC_ALL=C
export LC_ALL
# `cd` looks where it is told to and nowhere else, here and in what this
# starts.
unset CDPATH
# The path whole: `$(dirname "$0")` or `$(pwd)` would lose a line break at the
# end of a name, and give the path of what lies beside it. So no command reads
# the first, a dot ends what is read of the second, and the dot and the line
# break that pwd adds are taken off. And by -P: what is above a symbolic link
# is above the directory it leads to, for the shell as for the system, and not
# in the checkout that holds the link.
case $0 in */*) here=${0%/*} ;; *) here=. ;; esac
root=$(cd -P "$here/.." && pwd && printf .) || exit 1
root=${root%??}
target=x86_64-unknown-linux-gnu
static="-C target-feature=+crt-static"
entry="-C link-arg=-Wl,-e,vertex_entry"
# The test files that may run without naming the command they start:
# internal.rs starts itself, to see a panic reported, and release_recipe.rs
# starts this script with stand-ins, and holds that these two are all.
silent="internal release_recipe"

usage() {
    sed -n 's/^#   \(orchestration\/release-build\.sh\)/usage: \1/p' "$0" >&2
    exit 64
}

fail() {
    printf 'release build: %s\n' "$1" >&2
    exit 1
}

# The digest of a file, or a failure: ask for it by `name=$(sha256 FILE) ||
# exit 1`. In a pipeline, or inside another command's words, a sha256sum that
# fails would leave a blank, and one blank equals another.
sha256() {
    digest=$(sha256sum <"$1") || fail "sha256sum fails on $1"
    digest=${digest%% *}
    case $digest in *[!0-9a-f]*) digest= ;; esac
    [ "${#digest}" -eq 64 ] || fail "sha256sum gives no digest of $1"
    printf '%s\n' "$digest"
}

# Runs a program with RUSTFLAGS="$1" and only these of the caller's
# variables: RUSTC_WRAPPER, CARGO_ENCODED_RUSTFLAGS, a profile's variable or
# a target's would change the file, and nothing printed would say so. A Cargo
# configuration in CARGO_HOME or above the checkout is still read, as it is
# by every other check.
with_flags() {
    flags=$1
    shift
    env -i PATH="$PATH" LC_ALL=C \
        ${HOME:+HOME="$HOME"} \
        ${TMPDIR:+TMPDIR="$TMPDIR"} \
        ${CARGO_HOME:+CARGO_HOME="$CARGO_HOME"} \
        ${RUSTUP_HOME:+RUSTUP_HOME="$RUSTUP_HOME"} \
        ${RUSTUP_TOOLCHAIN:+RUSTUP_TOOLCHAIN="$RUSTUP_TOOLCHAIN"} \
        ${CARGO_BUILD_JOBS:+CARGO_BUILD_JOBS="$CARGO_BUILD_JOBS"} \
        CARGO_TARGET_DIR="$root/target" CARGO_BUILD_BUILD_DIR="$root/target" \
        RUSTFLAGS="$flags" \
        "$@"
}

# Goes to the root of the checkout, before anything is looked at, started or
# removed there. Where its path has a line break in it, it goes nowhere: what a
# build prints is one value to a line, and
# orchestration/check_before_cargo.sh refuses such a checkout as well.
enter_root() {
    case $root in *'
'*) fail "the path of this checkout has a line break in it, and the recipe works in no such place" ;; esac
    cd "$root" || fail "$root cannot be entered"
}

before_cargo() {
    orchestration/check_before_cargo.sh >&2 ||
        fail "orchestration/check_before_cargo.sh refuses this checkout"
}

finding() {
    printf 'check: %s: %s\n' "$file" "$1" >&2
    found=1
}

check_file() {
    file=$1
    found=0
    if [ ! -f "$file" ]; then
        finding "not a regular file"
        return 1
    fi
    command -v readelf >/dev/null || fail "readelf is needed (binutils)"
    header=$(readelf -hW -- "$file" 2>/dev/null)
    if ! printf '%s\n' "$header" | grep -Eq '^ *Class: +ELF64$' ||
        ! printf '%s\n' "$header" | grep -Eq '^ *Machine: +Advanced Micro Devices X86-64$' ||
        ! printf '%s\n' "$header" | grep -Eq '^ *Type: +(DYN|EXEC) '; then
        finding "not a 64-bit ELF executable for x86-64"
        return 1
    fi
    # A table that readelf could not read is not a table with nothing in it,
    # so one word of warning refuses the file.
    if ! warnings=$(readelf -ldsW -- "$file" 2>&1 >/dev/null) || [ -n "$warnings" ]; then
        finding "readelf cannot read its tables: $(printf '%s\n' "$warnings" | head -n 1)"
        return 1
    fi
    segments=$(readelf -lW -- "$file") && dynamic=$(readelf -dW -- "$file") &&
        symbols=$(readelf -sW -- "$file") || fail "readelf fails on $file"
    # The shell looks, and no tool: a grep that fails is not one that finds
    # nothing, and neither is a sed that names no library.
    case $segments in *" INTERP "*) finding "it names a program interpreter (PT_INTERP)" ;; esac
    libraries=$(printf '%s\n' "$dynamic" | sed -n 's/^.*(NEEDED).*\[\(.*\)\]$/\1/p')
    # Split at line breaks by the shell itself: a here-document needs a file
    # in some shells, and where none can be made the loop would not run.
    set -f
    IFS='
'
    for library in $libraries; do finding "it needs a shared library: $library"; done
    unset IFS
    set +f
    case $dynamic in *"(NEEDED)"*) [ -n "$libraries" ] || finding "it needs a shared library" ;; esac
    # Number, value, size, type, binding, visibility, section, name.
    entries=$(printf '%s\n' "$symbols" | awk '$4 == "FUNC" && $8 == "vertex_entry" { print $2 }')
    count=$(printf '%s' "$entries" | grep -c .)
    start=$(printf '%s\n' "$header" | sed -n 's/^ *Entry point address: *0x\([0-9a-f][0-9a-f]*\)$/\1/p')
    if [ "$count" -ne 1 ]; then
        finding "its symbol table holds $count function(s) vertex_entry, not 1"
    elif [ -z "$start" ] || [ "$start" = 0 ]; then
        finding "its entry address is ${start:-not to be read}"
    else
        entries=$(printf '%s\n' "$entries" | sed 's/^0*\(.\)/\1/')
        [ "$start" = "$entries" ] ||
            finding "its entry address is 0x$start, and vertex_entry is at 0x$entries"
    fi
    [ "$found" -eq 0 ] || return 1
    printf 'check: %s: linked statically, and entered at vertex_entry, 0x%s\n' "$file" "$start"
}

# The banner that the C library's archive holds, which names its version and
# the distribution's package: the archive `cc`, rustc's linker, takes.
c_library() {
    archive=$(cc -print-file-name=libc.a) && [ -f "$archive" ] ||
        fail "cc finds no libc.a: the C library's static archive is needed (Debian and Ubuntu: libc6-dev)"
    archive=$(readlink -f "$archive")
    banner=$(grep -a -o 'GNU C Library ([^)]*) [a-z]* release version [0-9.]*[0-9]' "$archive" | head -n 1)
    [ -n "$banner" ] || fail "$archive does not name its version"
    sum=$(sha256 "$archive") || exit 1
    printf 'C library: %s; %s, sha-256 %s\n' "$banner" "$archive" "$sum"
}

# The files here that are not as the commit $head has them, one to a line.
#
# git is asked in a repository made for this question. That one holds the
# commit, and the names that this checkout tracks without the times and marks
# it keeps of them, so git reads every file. And it has no settings, attributes
# or replaced commits: those of the user, of the machine and of this checkout
# can each hide a change. Of them all it takes over one list, .git/info/exclude,
# beside the .gitignore files: what the checkout itself ignores is not told of.
#
# The .gitattributes files in the checkout would still count, whoever put them
# there. Two things leave them out, so that git compares byte for byte:
# - that repository's info/attributes, which goes before them, undoes each
#   attribute by which git converts a file, in every version of git;
# - GIT_ATTR_SOURCE names the tree without files, which git knows, to be read in
#   their place. So none that a later git adds can hide a change either. A git
#   before 2.41 passes over it.
#
# An empty answer is one only where git has looked everywhere. A directory that
# it may not read it passes over, with a warning and status 0. So one word on
# standard error, whatever it is, and git cannot tell. Two things it passes over
# without a word, so they are said here for it:
# - a repository within this one that the revision names. git asks that one,
#   which goes by settings and marks of its own;
# - what no revision can hold: whatever is named .git below the top, a pipe, a
#   socket, a device. Cargo takes a pipe for a test. `find` looks at names and
#   types alone, and asks git of each directory first whether the checkout
#   ignores it, so it enters none that is ignored. A directory without files is
#   let pass: it adds none.
changes() {
    asked=$(mktemp -d 2>/dev/null) ||
        fail "no temporary directory can be made in ${TMPDIR:-/tmp}, to ask git there what is changed here"
    exec 3>&2
    trap 'rm -rf "$asked"' EXIT
    trap 'fail stopped 2>&3' HUP INT TERM
    {
        objects=$(with_flags "" git rev-parse --git-path objects) &&
            ignored=$(with_flags "" git rev-parse --git-path info/exclude) &&
            with_flags "" git ls-files -s -z >"$asked/names" &&
            mkdir "$asked/refs" "$asked/info" && printf '%s\n' "$head" >"$asked/HEAD" &&
            echo '* !text !crlf !eol !ident !filter !working-tree-encoding' >"$asked/info/attributes" &&
            in_asked git update-index -z --index-info <"$asked/names" &&
            in_asked git -c core.excludesFile="$ignored" \
                status --porcelain --untracked-files=all --ignore-submodules=none &&
            if grep -qz '^160000 ' "$asked/names"; then
                echo "a repository within this one says itself what is changed in it" >&2
            fi &&
            unnamed=$(in_asked find . -mindepth 1 -path ./.git -prune -o \
                \( -name .git -o ! -type f \) \
                -exec git -c core.excludesFile="$ignored" check-ignore -q {} \; -prune -o \
                \( -name .git -o ! -type f ! -type d ! -type l \) -print -prune) &&
            if [ -n "$unnamed" ]; then
                echo "git never names a .git below the top, a pipe, a socket or a device:" >&2
                printf '%s\n' "$unnamed" | cat -v >&2
            fi
    } 2>"$asked/said" && [ ! -s "$asked/said" ] && return
    cat "$asked/said" >&2
    fail "git cannot tell what is changed here"
}

# Runs a command that asks there, or one that starts git to ask there.
in_asked() {
    env -i PATH="$PATH" LC_ALL=C GIT_CONFIG_NOSYSTEM=1 GIT_ATTR_NOSYSTEM=1 \
        GIT_ATTR_SOURCE=4b825dc642cb6eb9a060e54bf8d69288fbee4904 \
        GIT_DIR="$asked" GIT_WORK_TREE="$root" GIT_OBJECT_DIRECTORY="$objects" "$@"
}

# Of this checkout: GIT_DIR and the like, in the caller's environment, would
# give another's, and so can git's configuration. So git must name this root as
# its top level, which orchestration/check_before_cargo.sh has asked as well,
# before anything was removed or built.
#
# What was made of the files here is the revision's only if they were as it has
# them when they were read. So it is asked before that and after it, and $1 is
# the line of the first time. A change made and put back in between is not seen.
revision() {
    toplevel=$(with_flags "" git rev-parse --show-toplevel && printf .)
    [ "$toplevel" = "$root
." ] || fail "git does not name $root as its top level, so the revision it tells is not this checkout's"
    head=$(with_flags "" git rev-parse HEAD) || fail "git cannot tell the revision"
    changes=$(changes) || exit 1
    now="revision: $head"
    [ -z "$changes" ] ||
        now="$now with $(printf '%s\n' "$changes" | grep -c .) uncommitted or untracked file(s): NOT the revision alone"
    first=${1-$now}
    [ "${first%% with *}" = "revision: $head" ] ||
        fail "the commit is not the one it was: '$first' before, and now '$now'"
    [ -n "$changes" ] || now=$first
    printf '%s\n' "$now"
}

# Removes each directory that Cargo may compile into, so that the file found
# there afterwards is one this run put there, of crates it compiled, linked
# now, and so that what it lints and tests is what the files here hold (issue
# #153). Cargo cannot be asked what is old:
# - it goes by the times of the sources. Where one was changed, built and put
#   back with its old time, it took the changed code for fresh and linked it,
#   under the name of a revision that does not hold it (issue #137);
# - it does not see that libc.a has changed: it would put back what it linked
#   with the old one, a C library without its fixes, under the new one's name.
# The directory, and not a list of crates, which would have to follow the
# workspace's. And by rm: with no crate named, `cargo clean --release --target`
# removes target/release/ and leaves the target's own (Cargo 1.100.1).
# What a symbolic link leads to may be somebody else's, so it is not touched.
remove_older() {
    for directory; do
        path=$directory
        while [ "$path" != "$root" ]; do
            [ ! -L "$path" ] || fail "$path is a symbolic link, and nothing is removed through one"
            path=${path%/*}
        done
    done
    for directory; do
        rm -rf "$directory" || fail "$directory cannot be removed"
    done
}

build() {
    profile=$1
    built=$root/target/$target/$profile/vertex
    before_cargo
    library=$(c_library) || exit 1
    revision=$(revision) || exit 1
    remove_older "$root/target/$target/$profile"
    set -- build --locked --target "$target" -p vertex-cli --bin vertex
    [ "$profile" = debug ] || set -- "$@" --release
    with_flags "$static $entry" cargo "$@" >&2 || fail "cargo build failed"
    checked=$(check_file "$built") || exit 1
    sum=$(sha256 "$built") || exit 1
    comment=$(readelf -p .comment -- "$built") || fail "readelf fails on $built"
    linker=$(printf '%s\n' "$comment" | sed -n 's/^ *\[ *[0-9a-f]*\]  *\(GCC\|Linker\)/\1/p' | paste -s -d ';' | sed 's/;/; /g')
    [ -n "$linker" ] || fail "$built does not name its linker"
    revision=$(revision "$revision") || exit 1
    toolchain=$(with_flags "" cargo --version) && compiler=$(with_flags "" rustc --version) ||
        fail "cargo or rustc does not say its version"
    printf 'executable: %s\n' "$built"
    printf 'sha-256: %s\n' "$sum"
    printf '%s\n' "$revision"
    printf 'profile: %s\n' "$profile"
    printf 'toolchain: %s; %s\n' "$compiler" "$toolchain"
    printf 'linker: %s\n' "$linker"
    printf '%s\n' "$library"
    printf 'flags: RUSTFLAGS="%s" cargo %s\n' "$static $entry" "$*"
    printf '%s\n' "$checked"
}

# Every file of tests/ that Cargo ran must have said which command it
# started, and named exactly this file, but the ones in $silent. With one
# test thread the harness has begun the line with the test's name. A file
# says so once: that it starts no other command besides is what
# tests/command_under_test.rs holds.
started_by() {
    file=$1 silent=$silent awk '
        BEGIN { file = ENVIRON["file"] }
        /^ *Running tests\/[a-z_0-9]*\.rs \(/ {
            name = $2; sub(/^tests\//, "", name); sub(/\.rs$/, "", name)
            ran[name] = 0; count++; next
        }
        /^ *Running / { name = "" ; next }
        (at = index($0, "command under test: ")) {
            said = substr($0, at)
            if (said == "command under test: " file) { if (name in ran) ran[name]++ } else other = said
        }
        END {
            split(ENVIRON["silent"], names, " ")
            for (i in names) excused[names[i]] = 1
            for (name in ran) {
                if (ran[name]) started++
                else if (!(name in excused)) { print "tests/" name ".rs does not say that it started it"; bad = 1 }
            }
            if (other) { print "another " other; bad = 1 }
            if (!started) { print "no test started it"; bad = 1 }
            if (bad) exit 1
            printf "%d of %d test files started it\n", started, count
        }'
}

# By the path it was given, an absolute one, for the check, the digest and the
# tests: one that a `cd` makes of it can be another file's, past a symbolic
# link or a line break. The tests get a directory of their own: the file may
# lie in any other that Cargo compiles into, and would be removed with it. In
# that one it is refused before anything is removed, by where it is and, for a
# link, by where the link is. Cargo compiles into its debug/, or by a
# build.target of the user's into the debug/ of that target's directory there.
test_file() {
    file=$1
    tested=$root/target/tested
    checked=$(check_file "$file") || exit 1
    real=$(readlink -f "$file") && beside=$(readlink -f "${file%/*}/.") ||
        fail "$file: readlink -f cannot tell where it lies"
    for path in "$real" "$beside/"; do
        case $path in "$tested"/*)
            fail "$file lies in $tested, where the tests are compiled and older builds are removed: copy it to another place" ;;
        esac
    done
    remove_older "$tested/debug" "$tested"/*/debug
    printf '%s\n' "$checked"
    before=$(sha256 "$file") || exit 1
    out=$(VERTEX_COMMAND=$file CARGO_TERM_COLOR=never CARGO_TERM_QUIET=false \
        CARGO_TARGET_DIR=$tested CARGO_BUILD_BUILD_DIR=$tested \
        cargo test -p vertex-cli --locked --no-fail-fast 2>&1)
    status=$?
    printf '%s\n' "$out"
    [ "$status" -eq 0 ] || fail "the tests fail against $file"
    files=$(printf '%s\n' "$out" | started_by "$file") || fail "against $file: $files"
    after=$(sha256 "$file") || exit 1
    [ "$after" = "$before" ] || fail "$file changed while it was tested"
    printf 'tested: %s, sha-256 %s, %s\n' "$file" "$before" "$files"
}

case $#:${1:-} in
1:--check | 1:--test | *:-h | *:--help) usage ;;
2:--check)
    check_file "$2"
    exit
    ;;
esac
case $#:${1:-release} in
2:--test)
    # Before the change of directory, for a relative path.
    case $2 in /*) given=$2 ;; *) given=$PWD/$2 ;; esac
    # What the tests and the last line say of it is one line.
    case $given in *'
'*) fail "the path of the file to test has a line break in it, and the recipe names it in one line" ;; esac
    enter_root
    before_cargo
    test_file "$given"
    ;;
0:release | 1:release | 1:debug)
    enter_root
    build "${1:-release}"
    ;;
1:--lint)
    enter_root
    before_cargo
    remove_older "$root/target/$target/debug"
    with_flags "$static" cargo clippy --target "$target" --workspace --all-targets --locked -- -D warnings ||
        fail "clippy refuses the static build"
    ;;
1:--revision | 2:--revision)
    enter_root
    shift
    revision "$@"
    ;;
*) usage ;;
esac
