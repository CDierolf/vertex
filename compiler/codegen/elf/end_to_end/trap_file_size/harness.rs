//! The tests of [`super`]'s own harness, which run no program: its
//! parsers of `/proc/<pid>/status`, its scripts, where its setups start the
//! write, its checks of the setups and its cap.

use super::{
    AT_ITS_DEFAULT, BLOCK, BLOCKED, IGNORED, Parent, SIGXFSZ_BIT, Setup, Start, assert_distinct,
    at_limit_0, filler, mask_of, no_limit, sigxfsz_in, sigxfsz_not_at_its_default, within_the_cap,
};
use crate::codegen::elf::end_to_end::BY_ZERO;

#[test]
fn each_script_is_the_one_its_setup_and_parent_give() {
    let at_0 = at_limit_0();
    assert_eq!(
        at_0.script(Parent::Leaves),
        "ulimit -f 0; exec \"$0\" 2>err"
    );
    assert_eq!(
        at_0.script(Parent::Ignores),
        "trap '' XFSZ; ulimit -f 0; exec \"$0\" 2>err"
    );
    assert_eq!(
        at_0.script(Parent::Blocks),
        "ulimit -f 0; exec env --block-signal=XFSZ \"$0\" 2>err"
    );
    let appended = Setup {
        limit: Some(1),
        before: filler(3),
        append: true,
        start: Start::Below(BLOCK - 3),
    };
    assert_eq!(
        appended.script(Parent::Leaves),
        "ulimit -f 1; exec \"$0\" 2>>err"
    );
    assert_eq!(no_limit().script(Parent::Leaves), "exec \"$0\" 2>err");
}

/// A status with `SigIgn` and `SigBlk` as given, among other lines.
fn status_with(ignored: &str, blocked: &str) -> String {
    format!(
        "Name:\tprogram\nSigPnd:\t0000000000000000\nSigBlk:\t{blocked}\n\
         SigIgn:\t{ignored}\nSigCgt:\t0000000000000000\n"
    )
}

#[test]
fn the_guard_passes_only_when_sigxfsz_is_neither_ignored_nor_blocked() {
    let clear = "0000000000000000";
    let bit_24 = "0000000001000000";
    let all_but_24 = "fffffffffeffffff";

    assert_eq!(sigxfsz_not_at_its_default(&status_with(clear, clear)), None);
    assert_eq!(
        sigxfsz_not_at_its_default(&status_with(all_but_24, all_but_24)),
        None
    );
    assert_eq!(
        sigxfsz_not_at_its_default(&status_with(bit_24, clear)).as_deref(),
        Some("SIGXFSZ in SigIgn (0000000001000000)")
    );
    assert_eq!(
        sigxfsz_not_at_its_default(&status_with(clear, bit_24)).as_deref(),
        Some("SIGXFSZ in SigBlk (0000000001000000)")
    );
    assert_eq!(
        sigxfsz_not_at_its_default("SigIgn:\t0000000000000000\n").as_deref(),
        Some("no SigBlk line")
    );
    assert_eq!(
        sigxfsz_not_at_its_default("SigIgnored:\t0\nSigBlk:\t0000000000000000\n").as_deref(),
        Some("no SigIgn line")
    );
}

#[test]
fn mask_of_reads_the_line_of_its_field_and_no_other() {
    let status = "SigIgnore:\t0\nSigIgn:\t0000000001000000\nSigBlk:\t0000000000000000\n";
    assert_eq!(mask_of(status, "SigIgn"), Some(SIGXFSZ_BIT));
    assert_eq!(mask_of(status, "SigBlk"), Some(0));
    assert_eq!(mask_of("SigIgnore:\t0\n", "SigIgn"), None);
    assert_eq!(
        sigxfsz_not_at_its_default(status).as_deref(),
        Some("SIGXFSZ in SigIgn (0000000001000000)")
    );
}

#[test]
fn a_setup_starts_where_its_limit_and_file_put_the_write() {
    let setup = |limit, length, append| Setup {
        limit,
        before: filler(length),
        append,
        start: Start::Unlimited,
    };
    for (limit, length, append, start) in [
        (Some(0), 0, false, Start::At),
        (Some(0), 7, false, Start::At),
        (Some(1), 7, false, Start::Below(BLOCK)),
        (Some(1), 7, true, Start::Below(BLOCK - 7)),
        (Some(1), BLOCK, true, Start::At),
        (Some(1), BLOCK + 1, true, Start::Past(1)),
        (Some(2), BLOCK + 1, true, Start::Below(BLOCK - 1)),
        (None, 7, true, Start::Unlimited),
    ] {
        assert_eq!(
            setup(limit, length, append).measured(BLOCK),
            start,
            "limit {limit:?}, {length} bytes, appended {append}"
        );
    }
}

#[test]
fn the_cap_admits_only_a_start_of_the_message_no_longer_than_the_room() {
    let message = BY_ZERO.as_bytes();
    let length = u64::try_from(message.len()).expect("a short message");
    assert!(within_the_cap(message, b"", 1));
    assert!(within_the_cap(message, b"v", 1));
    assert!(within_the_cap(message, b"vertex", 6));
    assert!(within_the_cap(message, b"vertex", 7));
    assert!(within_the_cap(message, message, length));
    assert!(!within_the_cap(message, b"ve", 1));
    assert!(!within_the_cap(message, message, length - 1));
    assert!(!within_the_cap(message, b"e", 1));
    assert!(!within_the_cap(message, b"\n", 1));
    assert!(!within_the_cap(message, b"x", 1));
}

#[test]
fn a_status_without_the_sigign_or_sigblk_line_is_not_clear() {
    let clear = "0000000000000000";
    let bit_24 = "0000000001000000";
    let missing = |field: &str| Err(format!("no {field} line"));
    assert_eq!(
        sigxfsz_in(&format!("SigBlk:\t{clear}\n")),
        missing("SigIgn")
    );
    assert_eq!(
        sigxfsz_in(&format!("SigIgn:\t{clear}\n")),
        missing("SigBlk")
    );
    let decoy = format!("SigIgnore:\t{clear}\nSigBlk:\t{clear}\n");
    assert_eq!(sigxfsz_in(&decoy), missing("SigIgn"));
    assert_eq!(sigxfsz_in(&status_with(clear, clear)), Ok(AT_ITS_DEFAULT));
    assert_eq!(sigxfsz_in(&status_with(bit_24, clear)), Ok(IGNORED));
    assert_eq!(sigxfsz_in(&status_with(clear, bit_24)), Ok(BLOCKED));
    assert_eq!(
        sigxfsz_not_at_its_default(&format!("SigBlk:\t{clear}\n")).as_deref(),
        Some("no SigIgn line")
    );
}

#[test]
#[should_panic(expected = "two setups: condition 1 (Unlimited, limit None) repeats an earlier one")]
fn assert_distinct_fails_on_a_setup_given_twice() {
    assert_distinct(&[at_limit_0(), no_limit()], "two setups");
    assert_distinct(&[no_limit(), no_limit()], "two setups");
}
