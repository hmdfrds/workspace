"""Those for how the last turn ended, since it is read from the conversation alone."""
import runpy
from pathlib import Path
_m = runpy.run_path(str(Path(__file__).parent / "mends.py"))
NAMES = ["an order that waited and begins is no news", "a newer version of an old one is news", "what waits has begun", "a card of ours is work", "Go on is no work", "a failure counts as an interruption",
         "an interruption is not read with a connection", "what was before the connection still counts"]
ALL = [m for m in _m["ALL"] if m[0] in NAMES]
assert len(ALL) == len(NAMES)
tested = _m["tested"]
