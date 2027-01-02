import runpy, os
_m = runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), "mistakes.py"))
ALL = [x for x in _m["ALL"] if "heard of it" in x[0] or "does not wait for our" in x[0]]
tested = _m["tested"]
