//! Whether what the checks and the recipe run is compiled from the files that
//! are there. Cargo goes by the times of the files, and takes one that is put
//! back with its old time for what it has compiled last (issue #153).

use crate::common::{Scratch, output_of};
use std::fs;
use std::path::Path;
use std::process::Command;

/// In `$1`, a workspace by the names that the scripts `$2` know, `tree`, with
/// the real scripts, Git and Cargo. Only Python and the limits are stood in
/// for. What the commit holds fails: the library each lint and the
/// documentation, and both test files. In its place lies what passes, with
/// another file the newest of the package, by which Cargo judges the
/// documentation. `bad` keeps the commit's files with their old times.
const WORKSPACE: &str = r##"
mkdir -p "$1/bin" "$1/home" "$1/tree/orchestration" "$1/tree/tools/cli/src" "$1/tree/tools/cli/tests" &&
    cp "$2"/*.sh "$1/tree/orchestration" && cd "$1/tree" || exit 99
printf '#!/bin/sh\n' >../bin/python3
printf '#!/bin/sh\nexec "$@"\n' >orchestration/capped
chmod 755 ../bin/python3 orchestration/capped
echo /target/ >.gitignore
cat >Cargo.toml <<'END'
[workspace]
resolver = "3"
members = ["tools/cli"]
END
cat >Cargo.lock <<'END'
version = 4

[[package]]
name = "vertex-cli"
version = "0.1.0"
END
cat >tools/cli/Cargo.toml <<'END'
[package]
name = "vertex-cli"
version = "0.1.0"
edition = "2024"

[[bin]]
name = "vertex"
path = "src/main.rs"
END
cat >tools/cli/src/main.rs <<'END'
#[unsafe(no_mangle)]
extern "C" fn vertex_entry() {}

fn main() {}
END
library() { printf '/// %s\npub fn same(one: bool) -> bool {\n    %s\n}\n' "$1" "$2" >tools/cli/src/lib.rs; }
tests() {
    for name in help unsafe_exception; do
        cat >"tools/cli/tests/$name.rs" <<END
use std::io::Write;

#[test]
fn says_what_it_started() {
    let command = std::env::var("VERTEX_COMMAND").unwrap_or_default();
    writeln!(std::io::stderr(), "command under test: {command}").expect("standard error");
    assert!($1);
}
END
    done
}
library 'What [`is_missing`] gives.' 'one == true' && tests '!command.is_ascii()' &&
    touch -t 202001010000 tools/cli/src/lib.rs tools/cli/tests/*.rs && cp -pR tools ../bad &&
    git init -q . && git add . && git -c user.name=nobody -c user.email=nobody commit -q -m "a checkout" &&
    library 'The same.' one && tests 'command.is_ascii()' && touch tools/cli/Cargo.toml || exit 99
"##;

/// What `checks.sh` ends with, its checks that fail, and its last line.
fn checked(top: &Path) -> (Option<i32>, Vec<String>, String) {
    // By a rustup's `cargo` no toolchain would be found without its home.
    let toolchain = Path::new(env!("CARGO")).parent().expect("a directory");
    let path = format!(
        "{}/bin:{}:/usr/bin:/bin",
        top.display(),
        toolchain.display()
    );
    let output = output_of(
        Command::new(top.join("tree/orchestration/checks.sh"))
            .env_clear()
            .env("PATH", path)
            .env("HOME", top.join("home"))
            .env("CARGO_BUILD_JOBS", "2"),
    );
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(out.contains("pass  test of the release package\n"), "{out}");
    let failed = out.lines().filter_map(|line| line.strip_prefix("FAIL  "));
    (
        output.status.code(),
        failed.map(str::to_owned).collect(),
        out.lines().last().unwrap_or_default().to_owned(),
    )
}

#[test]
fn a_file_put_back_with_its_old_time_is_compiled_again() {
    let scratch = Scratch::new();
    let top = fs::canonicalize(scratch.directory("a case")).expect("the scratch directory");
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orchestration");
    let shell = |text: &str| {
        let mut shell = Command::new("/bin/sh");
        shell.args(["-c", text, "sh"]).arg(&top).arg(&scripts);
        let output = output_of(shell.env_clear().env("PATH", "/usr/bin:/bin"));
        assert!(output.status.success(), "{output:?}");
        String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_owned()
    };
    shell(WORKSPACE);
    let head = shell(r#"git -C "$1/tree" rev-parse HEAD"#);

    // What passes is there, and then the commit's, as it was.
    let changed = " with 3 uncommitted or untracked file(s): NOT the revision alone";
    let wanted = (Some(0), vec![], format!("revision {head}{changed}"));
    assert_eq!(checked(&top), wanted);
    shell(r#"cp -pR "$1/bad/cli/src" "$1/bad/cli/tests" "$1/tree/tools/cli""#);

    let failing = [
        "lint",
        "test",
        "test of the sources",
        "documentation",
        "static lint",
        "test of the release build",
    ];
    let wanted = (
        Some(1),
        failing.map(str::to_owned).to_vec(),
        format!("revision {head}"),
    );
    assert_eq!(checked(&top), wanted);
}
