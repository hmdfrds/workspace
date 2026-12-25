Closes #2

## What changed

- `docs/design/example/STORY.md`: one real change across a UI repo and a backend repo, told the way a good explanation should tell it. It is the content every design uses and the key the test readers are scored against.
- `docs/design/example/address-rules.mjs`: proves the biggest concern (R1) by replaying the old and new rule.

## Proof

Each line of the key names its file and line at the merged commits, or the comment it quotes. `node docs/design/example/address-rules.mjs` first checks itself against four of DSpace's own test cases, then shows which titles change.

## Tests run

- The script above: 4 of 4 known cases match, 4 of 6 sample titles change.
- Not done: DSpace itself was not run. There is no Java on this PC.

## Decision

None.
