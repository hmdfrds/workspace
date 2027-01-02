"""Those that no test saw at first, and the new ones."""
import runpy
from pathlib import Path
_m = runpy.run_path(str(Path(__file__).parent / "all.py"))
NAMES = ["broken work has no Go on", "the field does not say why it waits", "broken off while the program still looks", "a lost chat is not said", "what was on its way is lost from sight",
         "the place of a deleted one is forgotten", "a first start counts as a lost chat", "a guard that does not answer is not said", "a file that is gone is not said above the field", "a file that is gone is not said"]
ALL = [m for m in _m["ALL"] if m[0] in NAMES]
assert len(ALL) == len(NAMES)
tested = _m["tested"]
