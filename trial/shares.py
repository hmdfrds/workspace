"""Does a test see each deliberate mistake? shares.py LIST ROOT [SHARE OF]: on several machines at once, the right code first, then one mistake at a time, each file put back.
(`plant.py` beside it is the short way for one package.)

LIST is a Python file with `ALL`, a list of (name, file, words that stand there once, words instead), and `tested(file)`, what `blood test` gets for a mistake in that file, the nearest first.
Without SHARE it only looks whether each place is there once. It ends with 1 when a mistake stayed unseen, and with the words of the test when the right code fails."""
import os
import re
import runpy
import subprocess
import sys
from pathlib import Path

listed = runpy.run_path(sys.argv[1])
ALL, tested = listed["ALL"], listed["tested"]
root = Path(sys.argv[2])
for name, file, was, now in ALL:
    n = (root / file).read_text(encoding="utf-8").count(was)
    assert n == 1 and was != now, (name, n)
print(len(ALL), "mistakes", flush=True)
if len(sys.argv) < 5:
    sys.exit()


def run(what):
    r = subprocess.run(["blood", "test", *what, "--timeout", os.environ.get("TIMEOUT", "300")], cwd=root, capture_output=True, text=True, encoding="utf-8", errors="replace")
    lines = (r.stdout + r.stderr).splitlines()
    return r.returncode, [x[:300] for x in lines if "assert failed" in x or "listed=" in x or "rejected" in x or x.startswith("error")][:4], r.stdout + r.stderr


mine = ALL[int(sys.argv[3])::int(sys.argv[4])]
for what in sorted({tuple(w) for m in mine for w in tested(m[1])}):
    code, said, out = run(what)
    print("right", what, code, said, flush=True)
    if code:
        sys.exit(out[-3000:])
unseen = 0
for name, file, was, now in mine:
    path = root / file
    raw = path.read_bytes()
    try:
        path.write_bytes(raw.decode("utf-8").replace(was, now).encode("utf-8"))
        for what in tested(file):
            code, said, out = run(what)
            if code:
                break
        # Code that does not compile proves nothing about a test.
        seen = bool(code) and re.search(r"failed=[1-9]", out) is not None
        unseen += not seen
        print("SEEN" if seen else "NOT SEEN", "|", name, "|", what, said, flush=True)
    finally:
        path.write_bytes(raw)
sys.exit(1 if unseen else 0)
