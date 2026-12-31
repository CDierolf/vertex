"""compare_failures.py OUTPUT EXPECTED: the tests that failed in a unittest run against a list
written before the run. Prints the comparison and always exits 0."""
import pathlib
import re
import sys

text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8", errors="replace")
failed = {f"{where.split('.')[-2]}.{test}"
          for test, where in re.findall(r"^(?:FAIL|ERROR): (\w+) \(([\w.]+)\)", text, re.M)}
expected = {line.strip() for line in pathlib.Path(sys.argv[2]).read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.startswith("#")}
for name in sorted(failed & expected):
    print("failed as expected:  ", name)
for name in sorted(failed - expected):
    print("FAILED, NOT EXPECTED:", name)
for name in sorted(expected - failed):
    print("EXPECTED, DID NOT FAIL:", name)
print(f"{len(failed)} failed, {len(expected)} expected:",
      "the same" if failed == expected else "THEY DIFFER")
