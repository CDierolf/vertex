//! The manifest reader's cases and item 3's rules, written by hand from
//! TOML 1.0 and Cargo's reading of a manifest, before the reader existed.

use super::manifest::{Role, Table, Value, check, parse};

fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

/// The value at the dotted `keys` of `table`.
fn at<'t>(table: &'t Table, keys: &[&str]) -> Option<&'t Value> {
    let (last, parents) = keys.split_last()?;
    let mut current = table;
    for key in parents {
        match current.get(*key)? {
            Value::Table(inner) => current = inner,
            _ => return None,
        }
    }
    current.get(*last)
}

fn parsed(source: &str) -> Table {
    parse(source).unwrap_or_else(|error| panic!("{source:?}: {error}"))
}

const WORKSPACE: &str = "[workspace]\nmembers = [\"a\"]\n\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\nmissing_docs = \"warn\"\n\n[workspace.lints.clippy]\ntodo = \"warn\"\n";

const EXCEPTION: &str = "[package]\nname = \"x\"\n\n[lints.rust]\nunsafe_code = \"deny\"\nmissing_docs = \"warn\"\n\n[lints.clippy]\ntodo = \"warn\"\n";

const MEMBER: &str = "[package]\nname = \"m\"\n\n[lints]\nworkspace = true\n";

/// What item 3 finds in `source`, read as a manifest of `role` in the
/// workspace of [`WORKSPACE`].
fn findings(source: &str, role: Role) -> Vec<String> {
    check(&parsed(source), role, &parsed(WORKSPACE))
}

#[test]
fn tables_keys_and_values() {
    let table = parsed(WORKSPACE);
    assert_eq!(
        at(&table, &["workspace", "lints", "rust", "unsafe_code"]),
        Some(&text("forbid"))
    );
    assert_eq!(
        at(&table, &["workspace", "members"]),
        Some(&Value::Array(vec![text("a")]))
    );
    assert_eq!(
        at(&parsed("a = true\nb = false"), &["b"]),
        Some(&Value::Boolean(false))
    );
    assert_eq!(
        at(&parsed("n = 1_000 # a comment"), &["n"]),
        Some(&Value::Other("1_000".into()))
    );
}

#[test]
fn the_three_spellings_of_the_same_lints_table_are_one_table() {
    for source in [
        "[lints]\nworkspace = true\n",
        "lints.workspace = true\n",
        "lints = { workspace = true }\n",
        "[ \"lints\" ]\n'workspace' = true\n",
    ] {
        assert_eq!(
            at(&parsed(source), &["lints", "workspace"]),
            Some(&Value::Boolean(true)),
            "{source:?}"
        );
    }
}

#[test]
fn quoted_keys_are_read_with_their_escapes() {
    let table = parsed("[package]\n\"\\u0062uild\" = \"x.rs\"\n");
    assert_eq!(at(&table, &["package", "build"]), Some(&text("x.rs")));
    assert_eq!(
        at(
            &parsed("[lib]\n'proc-macro' = true"),
            &["lib", "proc-macro"]
        ),
        Some(&Value::Boolean(true))
    );
    assert_eq!(
        at(&parsed("a . \"b\" . c = 1"), &["a", "b", "c"]),
        Some(&Value::Other("1".into()))
    );
}

#[test]
fn strings_of_every_kind() {
    let table = parsed(
        "a = \"x\\ty\\\"\"\nb = 'c:\\\\d'\nc = \"\"\"\none\ntwo\"\"\"\nd = '''\nraw\\'''\ne = \"\"\"a \\\n   b\"\"\"\n",
    );
    assert_eq!(at(&table, &["a"]), Some(&text("x\ty\"")));
    assert_eq!(at(&table, &["b"]), Some(&text("c:\\\\d")));
    assert_eq!(at(&table, &["c"]), Some(&text("one\ntwo")));
    assert_eq!(at(&table, &["d"]), Some(&text("raw\\")));
    assert_eq!(at(&table, &["e"]), Some(&text("a b")));
}

#[test]
fn arrays_inline_tables_and_arrays_of_tables() {
    let table = parsed(
        "x = [\n  \"rlib\", # one\n  \"proc-macro\",\n]\ny = { a.b = 1, c = [1, [2]] }\n[[bin]]\nname = \"a\"\n[[bin]]\nname = \"b\"\n",
    );
    assert_eq!(
        at(&table, &["x"]),
        Some(&Value::Array(vec![text("rlib"), text("proc-macro")]))
    );
    assert_eq!(
        at(&table, &["y", "a", "b"]),
        Some(&Value::Other("1".into()))
    );
    let Some(Value::Array(bins)) = at(&table, &["bin"]) else {
        panic!("no [[bin]] array: {table:?}");
    };
    assert_eq!(bins.len(), 2);
    assert_eq!(bins[1], Value::Table(parsed("name = \"b\"")));
}

#[test]
fn what_is_not_toml_is_an_error_and_not_a_panic() {
    for source in [
        "a = ",
        "a = \"open",
        "a = 1\na = 2",
        "[a\nb = 1",
        "a = [1, 2",
        "= 1",
        "a = '''x",
        "a = { b = 1",
    ] {
        assert!(parse(source).is_err(), "{source:?} was read");
    }
    let deep = format!("a = {}{}", "[".repeat(100_000), "]".repeat(100_000));
    assert!(parse(&deep).is_err(), "100,000 nested arrays were read");
}

#[test]
fn the_manifests_as_they_should_be_have_no_findings() {
    assert_eq!(findings(WORKSPACE, Role::Root), [""; 0]);
    assert_eq!(findings(EXCEPTION, Role::Exception), [""; 0]);
    assert_eq!(findings(MEMBER, Role::Other), [""; 0]);
}

#[test]
fn a_manifest_that_does_not_take_the_workspace_lints_is_refused() {
    assert_eq!(findings("[package]\nname = \"m\"\n", Role::Other).len(), 1);
    assert_eq!(
        findings(
            "[package]\n[lints.rust]\nunsafe_code = \"allow\"\n",
            Role::Other
        )
        .len(),
        1
    );
    assert_eq!(
        findings(
            &format!("{MEMBER}[lints.rust]\nx = \"warn\"\n"),
            Role::Other
        )
        .len(),
        1
    );
    assert_eq!(
        findings("[lints]\nworkspace = false\n", Role::Other).len(),
        1
    );
    // A manifest with no package is refused too: it takes no lints.
    assert_eq!(findings("[workspace]\n", Role::Other).len(), 1);
}

#[test]
fn the_exception_table_must_be_the_workspace_table_with_deny() {
    let missing = EXCEPTION.replace("todo = \"warn\"\n", "");
    assert_eq!(findings(&missing, Role::Exception).len(), 1);
    let extra = format!("{EXCEPTION}unsafe-code = \"allow\"\n");
    assert_eq!(findings(&extra, Role::Exception).len(), 1);
    let allowed = EXCEPTION.replace("\"deny\"", "\"allow\"");
    assert_eq!(findings(&allowed, Role::Exception).len(), 1);
    assert_eq!(findings(MEMBER, Role::Exception).len(), 1);
}

#[test]
fn the_root_must_keep_forbid() {
    assert_eq!(
        findings(&WORKSPACE.replace("\"forbid\"", "\"deny\""), Role::Root).len(),
        1
    );
    let both = WORKSPACE.replace("missing_docs", "unsafe-code = \"allow\"\nmissing_docs");
    assert_eq!(findings(&both, Role::Root).len(), 1);
    let table_form = WORKSPACE.replace("\"forbid\"", "{ level = \"forbid\", priority = -1 }");
    assert_eq!(findings(&table_form, Role::Root), [""; 0]);
}

#[test]
fn a_build_script_or_a_proc_macro_is_refused() {
    assert_eq!(
        findings(&format!("{MEMBER}[package.metadata]\n"), Role::Other),
        [""; 0]
    );
    for addition in ["build = \"build.rs\"", "build = true"] {
        let source = MEMBER.replace("name = \"m\"", &format!("name = \"m\"\n{addition}"));
        assert_eq!(findings(&source, Role::Other).len(), 1, "{addition}");
    }
    let source = MEMBER.replace("name = \"m\"", "name = \"m\"\nbuild = false");
    assert_eq!(findings(&source, Role::Other), [""; 0]);
    for addition in [
        "[lib]\nproc-macro = true\n",
        "[lib]\nproc_macro = true\n",
        "[lib]\ncrate-type = [\"proc-macro\"]\n",
        "[lib]\ncrate_type = [\"rlib\", \"proc-macro\"]\n",
    ] {
        assert_eq!(
            findings(&format!("{MEMBER}{addition}"), Role::Other).len(),
            1,
            "{addition}"
        );
        assert_eq!(
            findings(&format!("{EXCEPTION}{addition}"), Role::Exception).len(),
            1,
            "{addition}"
        );
    }
}
