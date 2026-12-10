//! The manifest reader's cases and item 3's rules, written by hand from
//! TOML 1.0 and Cargo's reading of a manifest, before the reader existed.

use super::manifest::{Role, Table, Value, check, manifest_named, parse};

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

// The cases below were added after the mutation check of pull request #61:
// each fails on a mutation of the reader or of item 3's rules that the
// cases above let through.

#[test]
fn the_root_given_unsafe_code_as_a_table_must_give_the_level_forbid() {
    // Cargo 1.100.1 reads both forms: `{ level = "allow" }` lets an `unsafe`
    // block compile, `{ level = "forbid" }` refuses it, as the text forms do.
    let allowed = WORKSPACE.replace("\"forbid\"", "{ level = \"allow\" }");
    assert_eq!(findings(&allowed, Role::Root).len(), 1);
    let no_level = WORKSPACE.replace("\"forbid\"", "{ priority = 1 }");
    assert_eq!(findings(&no_level, Role::Root).len(), 1);
    let forbidden = WORKSPACE.replace("\"forbid\"", "{ level = \"forbid\" }");
    assert_eq!(findings(&forbidden, Role::Root), [""; 0]);
}

#[test]
fn a_package_at_the_root_takes_the_workspace_lints_too() {
    let package = format!("{WORKSPACE}\n[package]\nname = \"root\"\n");
    assert_eq!(findings(&package, Role::Root).len(), 1);
    let with_lints = format!("{package}\n[lints]\nworkspace = true\n");
    assert_eq!(findings(&with_lints, Role::Root), [""; 0]);
}

#[test]
fn the_exception_needs_the_roots_workspace_lints() {
    let root = parsed("[workspace]\nmembers = [\"a\"]\n");
    let found = check(&parsed(EXCEPTION), Role::Exception, &root);
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn a_proc_macro_is_refused_in_every_kind_of_target_and_false_is_not_one() {
    for kind in ["bin", "example", "test", "bench"] {
        let source = format!("{MEMBER}\n[[{kind}]]\nname = \"t\"\nproc-macro = true\n");
        assert_eq!(findings(&source, Role::Other).len(), 1, "{kind}");
    }
    for addition in [
        "[lib]\nproc-macro = false\n",
        "[[bin]]\nname = \"t\"\nproc_macro = false\n",
    ] {
        assert_eq!(
            findings(&format!("{MEMBER}{addition}"), Role::Other),
            [""; 0],
            "{addition}"
        );
    }
}

#[test]
fn spaces_tabs_and_line_ends_as_toml_has_them() {
    let table = parsed("[package]\r\nname\t=\t\"x\"\r\n\r\n[lints]\r\nworkspace = true\r\n");
    assert_eq!(at(&table, &["package", "name"]), Some(&text("x")));
    assert_eq!(
        at(&table, &["lints", "workspace"]),
        Some(&Value::Boolean(true))
    );
    assert_eq!(
        at(&parsed("x = {}"), &["x"]),
        Some(&Value::Table(Table::new()))
    );
    assert_eq!(
        at(&parsed("x = { a = {}, b = [] }"), &["x", "a"]),
        Some(&Value::Table(Table::new()))
    );
}

#[test]
fn every_escape_toml_has() {
    let table = parsed("a = \"\\b\\t\\n\\f\\r\\\"\\\\\"\nb = \"\\u00e9\\U0001F600\"\n");
    assert_eq!(at(&table, &["a"]), Some(&text("\u{8}\t\n\u{c}\r\"\\")));
    assert_eq!(at(&table, &["b"]), Some(&text("é😀")));
}

#[test]
fn multi_line_strings_end_at_three_to_five_quotes() {
    let table = parsed(
        "a = \"\"\"x\"\"\"\"\"\nb = '''y''''\nc = \"\"\"two \"\" quotes\"\"\"\nd = '''\none\ntwo\n'''\ne = \"\"\"a \\  \n   b\"\"\"\n",
    );
    assert_eq!(at(&table, &["a"]), Some(&text("x\"\"")));
    assert_eq!(at(&table, &["b"]), Some(&text("y'")));
    assert_eq!(at(&table, &["c"]), Some(&text("two \"\" quotes")));
    assert_eq!(at(&table, &["d"]), Some(&text("one\ntwo\n")));
    assert_eq!(at(&table, &["e"]), Some(&text("a b")));
    assert!(
        parse("a = \"\"\"x\"\"\"\"\"\"").is_err(),
        "six quotes in a row"
    );
}

#[test]
fn dates_and_floats_are_values_of_their_own() {
    let table = parsed("d = 1979-05-27T07:32:00Z\nf = 3.14\ng = -1e3\n");
    assert_eq!(
        at(&table, &["d"]),
        Some(&Value::Other("1979-05-27T07:32:00Z".into()))
    );
    assert_eq!(at(&table, &["f"]), Some(&Value::Other("3.14".into())));
    assert_eq!(at(&table, &["g"]), Some(&Value::Other("-1e3".into())));
}

#[test]
fn nesting_is_read_to_128_and_refused_past_it() {
    // The value after `a =` is at depth 1, its key's, and what an array
    // holds is one deeper: a value at depth 129 is refused. The empty
    // innermost array of 128 nested arrays is at depth 128. (Before the
    // reviewer of `6be7420`'s R61-5 keys did not count, and the bound was
    // one array further.)
    let arrays = |depth: usize| format!("a = {}{}", "[".repeat(depth), "]".repeat(depth));
    assert!(parse(&arrays(128)).is_ok());
    assert!(parse(&arrays(129)).is_err());
    let inline = |depth: usize| {
        let mut text = String::from("a = ");
        text.push_str(&"{ b = ".repeat(depth));
        text.push('1');
        text.push_str(&" }".repeat(depth));
        text
    };
    // In an inline table its keys count: `1` under `a` and 127 `b`s is at
    // depth 128.
    assert!(parse(&inline(127)).is_ok());
    assert!(parse(&inline(128)).is_err());
}

#[test]
fn what_toml_refuses_is_an_error_with_its_line() {
    for source in [
        "a = 1 junk",
        "[a]\nx = 1\n[a]\n",
        "a = \"\\q\"",
        "a = \"one\ntwo\"",
        "a = 'one\ntwo'",
        "a = \"\\u00\"",
        "a = \"\\u00zz\"",
        "a = \"\\uD800\"",
        "a = \"\\U0001F6\"",
        "a = { b = 1 c = 2 }",
        "a = [1]\n[[a]]\n",
        "a = 1 b = 2",
        "[a] b = 1",
        "a = \"\\u+0e9\"",
    ] {
        assert!(parse(source).is_err(), "{source:?} was read");
    }
    let error = parse("a = 1\nb = 2\nc = = 3\n").expect_err("not TOML");
    assert!(error.starts_with("line 3:"), "{error}");
}

#[test]
fn a_workspace_below_the_root_is_not_refused_by_item_3() {
    // The record names this as a route item 3 does not close: a package
    // below the root that is a workspace of its own takes its own lints.
    // Cargo run at the root refuses two workspace roots; Cargo run inside it
    // builds it with `unsafe_code` allowed. Its sources are read by items 1,
    // 2 and 4 all the same, so an `unsafe` in them is refused there.
    let nested =
        format!("{MEMBER}\n[workspace]\n\n[workspace.lints.rust]\nunsafe_code = \"allow\"\n");
    assert_eq!(findings(&nested, Role::Other), [""; 0]);
}

// The cases below are the reviewer of `6be7420`'s R61-5 and its bounds:
// every key of a header or a dotted key counts toward the depth, as every
// array does, so that no manifest can exhaust the stack.

/// `count` keys joined by dots.
fn keys(count: usize) -> String {
    vec!["a"; count].join(".")
}

#[test]
fn r61_5_a_key_of_20000_parts_is_an_error_and_not_an_abort() {
    let error = parse(&format!("{} = 1\n", keys(20_000))).expect_err("20,000 keys");
    assert!(error.contains("deeper than 128"), "{error}");
    let error = parse(&format!("[{}]\n", keys(20_000))).expect_err("a header of 20,000");
    assert!(error.contains("deeper than 128"), "{error}");
    let error = parse(&format!("[[{}]]\n", keys(20_000))).expect_err("an array of 20,000");
    assert!(error.contains("deeper than 128"), "{error}");
    let error = parse(&format!("x = {{ {} = 1 }}\n", keys(20_000))).expect_err("inline");
    assert!(error.contains("deeper than 128"), "{error}");
}

#[test]
fn keys_count_toward_the_depth_at_the_bound_below_it_and_above_it() {
    // A value's depth is the number of keys above it, a header's and its
    // own, and of arrays around it: `a = 1` is at depth 1.
    assert!(parse(&format!("{} = 1\n", keys(127))).is_ok());
    assert!(parse(&format!("{} = 1\n", keys(128))).is_ok());
    assert!(parse(&format!("{} = 1\n", keys(129))).is_err());
    assert!(parse(&format!("[{}]\n", keys(128))).is_ok());
    assert!(parse(&format!("[{}]\n", keys(129))).is_err());
    // A header's keys and the key under it add up.
    assert!(parse(&format!("[{}]\n{} = 1\n", keys(100), keys(28))).is_ok());
    assert!(parse(&format!("[{}]\n{} = 1\n", keys(100), keys(29))).is_err());
    // Keys and arrays add up: the innermost array is at depth 128.
    let arrays = |key_count: usize, array_count: usize| {
        format!(
            "{} = {}{}\n",
            keys(key_count),
            "[".repeat(array_count),
            "]".repeat(array_count)
        )
    };
    assert!(parse(&arrays(1, 127)).is_ok());
    assert!(parse(&arrays(1, 128)).is_ok());
    assert!(parse(&arrays(1, 129)).is_err());
    assert!(parse(&arrays(100, 29)).is_ok());
    assert!(parse(&arrays(100, 30)).is_err());
    // Inside an inline table, its keys count.
    let inline = format!("{} = {{ {} = 1 }}\n", keys(100), keys(28));
    assert!(parse(&inline).is_ok());
    let inline = format!("{} = {{ {} = 1 }}\n", keys(100), keys(29));
    assert!(parse(&inline).is_err());
}

#[test]
fn a_named_path_is_read_lexically_from_its_manifests_directory() {
    let cases = [
        ("tools/cli", "../../compiler", Some("compiler/Cargo.toml")),
        ("tools/cli", "xfsz", Some("tools/cli/xfsz/Cargo.toml")),
        ("tools/cli", "./xfsz/", Some("tools/cli/xfsz/Cargo.toml")),
        ("", "compiler", Some("compiler/Cargo.toml")),
        ("compiler", "..", Some("Cargo.toml")),
        ("", ".", Some("Cargo.toml")),
        (
            "tools/cli",
            "../../target/probe",
            Some("target/probe/Cargo.toml"),
        ),
        ("tools/cli", "../../..", None),
        ("", "..", None),
        ("", "/tmp/probe", None),
        ("", "*/probe", None),
        ("", "probe?", None),
        ("", "[ab]", None),
    ];
    for (directory, path, manifest) in cases {
        assert_eq!(
            manifest_named(directory, path).as_deref(),
            manifest,
            "{directory} {path}"
        );
    }
}

// The cases below were added after the mutation check of `a156f5c`: each
// fails on a mutation of item 3's rules or of the reader's depth that the
// cases above let through, with the mutation agent's smallest input.

#[test]
fn a_project_table_is_refused_beside_a_package_too() {
    let both = format!("{MEMBER}\n[project]\nname = \"p\"\n");
    assert_eq!(
        findings(&both, Role::Other),
        ["item 3: a `[project]` table, which Cargo 1.100.1 reads as `[package]`"]
    );
}

#[test]
fn every_targets_path_is_checked_and_needs_its_dot() {
    let lib = "[lib]\npath = \"src/lib.rs\"\n";
    assert_eq!(
        findings(&format!("{MEMBER}{lib}"), Role::Other),
        [] as [String; 0]
    );
    // `src/librs` is a file Cargo compiles and the walk does not read.
    let undotted = format!("{MEMBER}[lib]\npath = \"src/librs\"\n");
    // A bad path in a target after a good `[lib]`, in each kind of target.
    let mut cases = vec![undotted];
    for kind in ["bin", "example", "test", "bench"] {
        cases.push(format!(
            "{MEMBER}{lib}\n[[{kind}]]\nname = \"t\"\npath = \"../t.rs\"\n"
        ));
    }
    for case in cases {
        let found = findings(&case, Role::Other);
        assert_eq!(found.len(), 1, "{case}\n{found:?}");
        assert!(found[0].contains("a target's `path`"), "{found:?}");
    }
}

#[test]
fn the_depth_counts_each_key_once_from_where_it_is() {
    // An array of tables' header counts its own keys, and not those of the
    // table before it.
    assert!(parse(&format!("[a]\n[[{}]]\n", keys(128))).is_ok());
    // A value counts the header above it: at depth 128, `x` holds no array.
    let error = parse(&format!("[{}]\nx = [[[1]]]\n", keys(127))).expect_err("129 deep");
    assert!(error.contains("deeper than 128"), "{error}");
    // An inline table's value counts every key of its dotted key: under a
    // header of 123 keys, `x` is at 124, `k.k.k` brings 127, and the two
    // arrays 129.
    assert!(parse(&format!("[{}]\nx = {{ k.k.k = [1] }}\n", keys(123))).is_ok());
    let error =
        parse(&format!("[{}]\nx = {{ k.k.k = [[1]] }}\n", keys(123))).expect_err("129 deep");
    assert!(error.contains("deeper than 128"), "{error}");
}
