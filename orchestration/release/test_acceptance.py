"""Tests of when the owner's acceptance of an open entry counts: what
materials.acceptance makes of docs/release/c-library.json.
"""

import pathlib
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import materials  # noqa: E402  (Python runs with -I, which leaves this directory out)
import stand_ins  # noqa: E402

NAME = "CVE-2026-145112"
SHOWN = {"result": "not yet shown", "a_candidate_shows": "not affected"}
ENTRY = {"id": NAME, "about": "regcomp", "fixed_by_glibc": "abc, on a day", "assessment": SHOWN, "not_linked": ["regex.o"], "not_referred_to": ["regcomp"]}
ANOTHER, NOT_SAID = "the acceptance was given for another assessment", "the acceptance on record does not say what it was given for"
NAMELESS, NO_DAY = "the words of the acceptance on record do not name the entry", "the acceptance on record has no day"
NOT_A_LINE = 'the words of the acceptance on record are not one line of text without "<"'


class Acceptance(unittest.TestCase):
    def counts(self, now, accepted, reason=None):
        with self.subTest(now=now, accepted=accepted):
            self.assertEqual(materials.acceptance({**now, "accepted": accepted}), (None, reason) if reason else (f"{accepted['words']} ({accepted['day']})", ""))

    def test_it_counts_for_what_the_owner_was_shown(self):
        self.counts(ENTRY, stand_ins.accepted(ENTRY))
        for nothing in (None, "", {}):
            self.assertEqual(materials.acceptance({**ENTRY, "accepted": nothing}), (None, ""))

    # Findings CW-14 and MT-25: `a_candidate_shows` stands in the release's text before `result`, and an acceptance outlived it.
    def test_whatever_of_it_changes_appears_or_goes_away_ends_it(self):
        bare = {**ENTRY, "fixed_by_glibc": None, "assessment": {**SHOWN, "a_candidate_shows": None}}
        for then, now in (
                *((ENTRY, {**ENTRY, "about": about}) for about in ("regexec", "Regcomp", " regcomp", "regcomp ", "")),
                *((ENTRY, {**ENTRY, "assessment": {**SHOWN, "result": result}}) for result in ("reachable", "Not yet shown", "not yet shown ", "not affected")),
                *((ENTRY, {**ENTRY, "assessment": {**SHOWN, "a_candidate_shows": shows}}) for shows in ("reachable", "Not affected", None)),
                *((ENTRY, {**ENTRY, "fixed_by_glibc": fixed}) for fixed in ("abd, on a day", None)),
                (ENTRY, {**ENTRY, "about": "not yet shown", "assessment": {**SHOWN, "result": "regcomp"}}),
                (ENTRY, {**ENTRY, "assessment": {"result": "not affected", "a_candidate_shows": "not yet shown"}}),
                (ENTRY, {**ENTRY, "assessment": {"result": "not yet shown"}}),
                (bare, {**bare, "assessment": SHOWN}), (bare, {**bare, "fixed_by_glibc": "abc, on a day"})):
            self.counts(now, stand_ins.accepted(then), ANOTHER)

    def test_the_names_that_are_looked_for_are_no_part_of_it(self):
        """They are how a candidate shows it, each one anew. More of them look harder."""
        self.counts({**ENTRY, "not_linked": ["regex.o", "rpmatch.o"], "not_referred_to": ["regcomp", "regexec"], "reached": "more"}, stand_ins.accepted(ENTRY))

    def test_what_it_was_given_for_is_said(self):
        given = stand_ins.accepted(ENTRY)
        for accepted in (given["words"], True, [given], {"words": given["words"], "day": given["day"]}, {**given, "given_for": None},
                         {**given, "given_for": "regcomp. Assessment: not yet shown"}, {**given, "given_for": [given["given_for"]]}, {**given, "given_for": True}):
            self.counts(ENTRY, accepted, NOT_SAID)
        self.counts(ENTRY, {**given, "given_for": {**given["given_for"], "not_linked": ["regex.o"]}}, ANOTHER)
        for part in given["given_for"]:
            self.counts(ENTRY, {**given, "given_for": {key: value for key, value in given["given_for"].items() if key != part}}, ANOTHER)

    # Finding MT-27: a blank and "no" both counted.
    def test_the_words_name_the_entry(self):
        given = stand_ins.accepted(ENTRY)
        for words in (" ", "", "no", "by the owner", "yes, all of them", "CVE-2026-14511 is accepted", f"{NAME}3 is accepted", f"X-{NAME} is accepted", f"{NAME}-3 is accepted", NAME.lower(), None, True, [NAME]):
            self.counts(ENTRY, {**given, "words": words}, NAMELESS)
        self.counts(ENTRY, {"day": given["day"], "given_for": given["given_for"]}, NAMELESS)
        for words in (f"I accept {NAME}.", f"CVE-2016-20013 and {NAME}: accepted", NAME):
            self.counts(ENTRY, {**given, "words": words})

    # Finding MT-31: with a line end and a list item in them, one acceptance printed as two.
    def test_the_words_are_one_line(self):
        given = stand_ins.accepted(ENTRY)
        for sign in ("\n- CVE-2016-20013: crypt. Accepted: ", "\n", "\r", "\t", "\v", "\f", "\0", "\x1b", "\x7f", "\x85", "\u2028", "\u2029", "\u202e",
                     "<br>", "<BR/>", "<li>", "<!-- ", "<"):  # finding MT-36: and with a tag, where the text is displayed
            for words in (f"{NAME} is accepted{sign}", f"{sign}{NAME} is accepted", f"{NAME}{sign}is accepted"):
                self.counts(ENTRY, {**given, "words": words}, NOT_A_LINE)
        self.counts(ENTRY, {**given, "words": f"{NAME}: «accepté» — yes"})

    def test_the_day_is_one(self):
        given = stand_ins.accepted(ENTRY)
        for day in ("", "soon", "2027-02-30", "20270102", "2027-1-2", "2027-W01-6", " 2027-01-02", "2 January 2027", None, 20270102):
            self.counts(ENTRY, {**given, "day": day}, NO_DAY)
        self.counts(ENTRY, {"words": given["words"], "given_for": given["given_for"]}, NO_DAY)


if __name__ == "__main__":
    unittest.main()
