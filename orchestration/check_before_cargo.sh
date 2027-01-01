#!/bin/sh
# What must hold before Cargo is run, asked of git and of the directory, not
# of anything Cargo builds: a file that steers the build can also switch off
# a test that Cargo runs.
#
# 1. Git tracks nothing under target/ at the root of the checkout.
#    Cargo builds into target/, and .gitignore leaves it out. A file added
#    there by force is a build output that comes with the checkout: in a
#    fresh clone Cargo took such outputs of a crate as fresh, where git wrote
#    them after the crate's sources, as it writes target/ after compiler/,
#    and did not compile those sources, so every check passed on code that no
#    tracked source holds (found by the implementing step of VTX-025, pull
#    request #61). target/ at the root is where orchestration/checks.sh and
#    CI make Cargo build: both set CARGO_TARGET_DIR and
#    CARGO_BUILD_BUILD_DIR, and with both set a Cargo configuration's
#    build.target-dir and build.build-dir moved nothing (Cargo 1.100.1, run
#    by the coordinator).
#
# 2. There is no Cargo configuration: git tracks no .cargo/config.toml and
#    no .cargo/config at any depth, and neither file exists at the root,
#    tracked or not.
#    The test of the sources that ADR-0011 adds refuses such a file, but
#    Cargo reads the file before it runs the test: a configuration whose
#    runner passes --skip to every test binary left that refusal out, and
#    every check passed (the reviewer agent of f153629, pull request #63).
#    Other keys can run a tracked script on every compile, or move rustc's
#    incremental cache. Git is asked first, so that the file cannot answer
#    for itself.
#
# 3. There is no toolchain file: git tracks no rust-toolchain.toml and no
#    rust-toolchain at any depth, and neither exists at the root, tracked or
#    not.
#    rustup reads such a file before it starts Cargo. One whose [toolchain]
#    path is absolute made rustup 1.29.3 run a program of the file's choosing
#    in Cargo's place, which printed a passing result (the reviewer agent of
#    42e37e7, pull request #63, on a scratch package). CI's checkout path is
#    known, so a tracked program could stand in for every Cargo step there,
#    and the test of the sources, which refuses such a file, would never
#    run.
#
# Before that, git must name the root of this checkout as its top level. Its
# configuration can name another (core.worktree), and a directory without a
# .git is a part of the checkout around it: git then says what that one
# tracks, and nothing of this one. Found by ChatGPT on pull request #143.
#
# It reads the index, so a file that is staged and not yet committed counts.
# It builds and runs nothing, so it needs no limits. It looks at no Cargo
# configuration above the root of the checkout or in CARGO_HOME: what is set
# outside the repository is outside every check.
set -u
# The root by its whole path: `$(dirname "$0")` or `$(pwd)` would lose a line
# break at the end of a name and give what lies beside it. A root with a line
# break in it is refused, as orchestration/release-build.sh does. And by -P:
# what is above a symbolic link is above the directory it leads to, for the
# shell as for the system.
unset CDPATH
case $0 in */*) here=${0%/*} ;; *) here=. ;; esac
cd -P "$here/.." || exit 2
case $PWD in *'
'*)
    echo "${0##*/}: the path of this checkout has a line break in it, and no check works in such a place" >&2
    exit 2
    ;;
esac
failed=0

# Git with these of the caller's variables and no other. GIT_DIR,
# GIT_INDEX_FILE and GIT_WORK_TREE name another repository or its files, and
# GIT_LITERAL_PATHSPECS takes `:(glob)` for a part of a name.
git() {
    env -i PATH="$PATH" LC_ALL=C ${HOME:+HOME="$HOME"} git "$@"
}

# A dot ends what is read, so that no line break is lost but the one that git
# adds: without it a name that ends in one is that of the directory beside it.
toplevel=$(git rev-parse --show-toplevel && printf .)
if [ "$toplevel" != "$PWD
." ]; then
    echo "${0##*/}: git does not name $PWD as its top level, so what it tracks is not this checkout's" >&2
    exit 2
fi

if ! outputs=$(git ls-files -- target); then
    echo "git ls-files failed: cannot tell what is tracked under target/"
    exit 2
fi
if [ -n "$outputs" ]; then
    echo "tracked under target/, which must hold only what a build makes:"
    printf '%s\n' "$outputs" | sed 's/^/  /'
    failed=1
else
    echo "tracked under target/: 0"
fi

if ! configurations=$(git ls-files -- \
    ':(glob)**/.cargo/config' ':(glob)**/.cargo/config.toml' \
    ':(glob)**/.cargo'); then
    echo "git ls-files failed: cannot tell whether a Cargo configuration is tracked"
    exit 2
fi
for file in .cargo/config .cargo/config.toml; do
    if [ -e "$file" ] || [ -L "$file" ]; then
        configurations=$(printf '%s\n%s (in the directory)' "$configurations" "$file")
    fi
done
configurations=$(printf '%s\n' "$configurations" | sed '/^$/d')
if [ -n "$configurations" ]; then
    echo "a Cargo configuration, which Cargo would read before any test runs:"
    printf '%s\n' "$configurations" | sed 's/^/  /'
    failed=1
else
    echo "Cargo configurations: 0"
fi

if ! toolchains=$(git ls-files -- \
    ':(glob)**/rust-toolchain' ':(glob)**/rust-toolchain.toml'); then
    echo "git ls-files failed: cannot tell whether a toolchain file is tracked"
    exit 2
fi
for file in rust-toolchain rust-toolchain.toml; do
    if [ -e "$file" ] || [ -L "$file" ]; then
        toolchains=$(printf '%s\n%s (in the directory)' "$toolchains" "$file")
    fi
done
toolchains=$(printf '%s\n' "$toolchains" | sed '/^$/d')
if [ -n "$toolchains" ]; then
    echo "a toolchain file, which rustup would read before Cargo starts:"
    printf '%s\n' "$toolchains" | sed 's/^/  /'
    failed=1
else
    echo "toolchain files: 0"
fi
exit "$failed"
