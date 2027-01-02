"""Those about what waits, since a report counts as no order."""
import runpy
from pathlib import Path
_m = runpy.run_path(str(Path(__file__).parent / "mends.py"))
NAMES = ["the report of a helper counts as an order", "an order on its way does not count", "a Stop offers Go on for what it ended"]
ALL = [m for m in _m["ALL"] if m[0] in NAMES]
assert len(ALL) == len(NAMES)
tested = _m["tested"]
