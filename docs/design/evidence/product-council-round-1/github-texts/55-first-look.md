First look at the six proposals, before the check, the independent tests and the debate are done. Nothing is decided.

**Four of six put the same thing at the heart, without seeing each other's work:** the request. The app compares what was asked for with what really changed and shows only the difference. One screen around the request instead of eight pages. The other two: the software described in plain sentences with the AI's changes marked in them, and the few situations in which the software now behaves differently, before and now.

**Checked by hand on one real change** (backend `caabbb95`, which replaces a licence service; 23 files, 1,130 lines added, 1,432 removed). Next to the expected change, `cc.submit.addbitstream` and `cc.license.locale` are gone and `cc.license.classfilter` has another value.
Correction to the proposal: it says that no description names these settings. Commit messages inside the change name two of the three. Only `cc.submit.addbitstream` ("Store license bitstream during web submission") is named nowhere.

**The weak spot that the proposals name themselves:** a wrong edit in a place where work was expected is not seen by the comparison. The planted-edit test has to show how bad that is.
