"""The planted faults of round 1, section 19, in the program: each has to turn a row with the whole window and a real opencode red."""
P = "pkg/opencode/policy.blood"
SPARED = "      if (n.works >= nr || n.due >= nr && !n.flies) return {ok:true, spared:true}\n"
OWN = "const nr = Number.isSafeInteger(own) && own >= 0 ? own : "
STILL = """    const still = async n => { while (n.ending) await n.ending.catch(() => {}) }
    // Decided and begun in one tick, so an order either raised `due` before it or waits for it.
    const quit = async (n, resume = false) => {
      const job = ctx.session.interrupt({sessionID:n.id, resume})
"""
LATE = """    const still = async n => {}
    const quit = async (n, resume = false) => {
      const job = nap(80).then(() => ctx.session.interrupt({sessionID:n.id, resume:false}))
"""
ALL = [
    ("b1: interrupt only", P, "stop:why ? Infinity : now.stop,", "stop:0,"),
    ("b2: the guard reads the file, but is not told", P, "      Object.assign(h, next)\n      await ordered(h, () => change(h, stopped", "      await ordered(h, () => change(h, stopped"),
    ("d: an order gets its number when it arrives", P, OWN, "const nr = "),
    ("f: our interrupt does not ask whose work it ends", P, SPARED, ""),
    ("g: an order does not wait for our interrupt, which comes 80 ms late", P, STILL, LATE),
    ("h: a newer order that has arrived is enough", P, "if (n.works < w.stop) { await prevent(n, n.due >= w.stop); return }", "if (n.due < w.stop) { await prevent(n); return }"),
]


def tested(file):
    return [["app", "-k", "killing at work: a"]]
