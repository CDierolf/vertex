"""equivalent_path.py FASTPATH LIST: path_segments() as it is, and with the defect M05e, on every
text of up to 6 characters from "/", ".", "a", a backslash, a line feed and a space, and on values
that are no text. The answers, refusals and their messages included, have to be the same."""
import importlib.util
import itertools
import json
import pathlib
import sys
import tempfile

source = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
defect, = [m for m in json.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf-8"))
           if m["name"].startswith("M05e ")]
assert source.count(defect["old"]) == 1


def load(directory, name, text):
    path = pathlib.Path(directory, name + ".py")
    path.write_text(text, encoding="utf-8")
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.path_segments


def answer(function, value):
    try:
        return function(value)
    except Exception as error:  # the kind and the words of a refusal are compared
        return type(error).__name__, str(error)


with tempfile.TemporaryDirectory() as directory:
    as_it_is = load(directory, "as_it_is", source)
    changed = load(directory, "changed", source.replace(defect["old"], defect["new"]))
    values = ["".join(text) for size in range(7) for text in itertools.product("/.a\\\n ", repeat=size)]
    values += [None, True, 3, [], ["/a"], b"/a", "/" * 5000, "/\ud800"]
    different = [v for v in values if answer(as_it_is, v) != answer(changed, v)]
    accepted = sum(not isinstance(v, str) or not v.startswith("/") for v in values
                   if answer(as_it_is, v)[:1] not in (("ValueError",), ("TypeError",)))
    absolute = [v for v in values if isinstance(v, str) and v.startswith("/")]
    refused = sum(answer(changed, v)[0] == "ValueError" for v in absolute)
print(f"{len(values)} values, {accepted} accepted; {len(absolute)} begin with /, and with the defect "
      f"{refused} of them are refused; {len(different)} answers differ: {different[:5]}")
sys.exit(1 if different or refused != len(absolute) else 0)
