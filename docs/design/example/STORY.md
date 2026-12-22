# The example change, and what a good explanation of it says

One real change that every design in round 1 draws. This page is both the content the designers use and the answer key the test readers are scored against (issue #2).

- **UI:** [DSpace/dspace-angular#5475](https://github.com/DSpace/dspace-angular/pull/5475), merged as `a2e5efe0`, 17 files, +526 −25, by FrancescoMolinaro.
- **Backend:** [DSpace/DSpace#12281](https://github.com/DSpace/DSpace/pull/12281), merged as `ed3c1c54`, 7 files, +363 −13, by AdamF42.
- Both are BSD-3-Clause. Line numbers below are at those two commits. Get the changes with `gh pr diff 5475 -R DSpace/dspace-angular` and `gh pr diff 12281 -R DSpace/DSpace`.

DSpace is a website where universities keep papers, theses and data. Each of those is an "item". An item can have its own readable web address, like `/items/smith-john`, instead of a long ID.

## In one sentence

Items with a bad web address used to break their own page. Now the page still opens, or says exactly what is wrong and where to fix it.

## What changed

| | Fact | Proof |
|---|---|---|
| F1 | **Two items share an address:** the page used to say only "Error fetching item". Now it names every item that shares it and, when logged in, links straight to fixing them. | UI `custom-url-conflict-error.component.html:1-27`, `item-page.component.ts:175-184`, `en.json5:1984` |
| F2 | **An address with unsupported letters** (Arabic, Cyrillic, Chinese): the page used to load forever. Now it opens under the item's long ID, with a warning that stays until closed. | UI `item-page.resolver.ts:85-105`. The old behaviour is in [dspace-angular#5337](https://github.com/DSpace/dspace-angular/issues/5337): "infinite loading state" |
| F3 | **Saving an edit that has mistakes** now shows which part is wrong. It used to just refuse. | UI `dspace-rest.service.ts:162` keeps the server's error list, `submission-objects.effects.ts:181` reads it |
| F4 | **Backend:** the rule for allowed letters moved to one shared place. The rule itself is the same. | Backend `CustomUrlUtils.java:31`, same pattern as the line removed from `CustomUrlValidator.java` |
| F5 | **Backend:** the way an address is made from a title changed. See R1. | Backend `CustomUrlServiceImpl.java:240` |

The two halves belong together: UI and backend, merged 7 seconds apart on 2026-04-20.

## Why

**They wrote this:**

- W1. Both bugs were release blockers. [dspace-angular#5078](https://github.com/DSpace/dspace-angular/issues/5078): "it **must be resolved prior to 10.0**".
- W2. The UI half grew because of the backend half. On 15 April the reviewer tdonohue tested the backend change and found "you don't get a nice error message" and that through the Administer screen "there is no validation". On 17 April FrancescoMolinaro added both fixes to the UI change. That is why one UI change does three things.

**A guess, and it must be labelled as one:**

- W3. The bug report asked for the opposite of what was built. It expected "The item page should load successfully when accessed via a custom URL containing non-Latin characters." The change forbids such addresses instead. Nobody wrote down why. It may simply have been the quicker way out of a release blocker.

## What to be careful about, biggest first

| | Concern | Proof | Said by |
|---|---|---|---|
| R1 | **New addresses can glue words together.** "Input/Output models" became `input-output-models` before and becomes `inputoutput-models` now. "Research&Development" becomes `researchdevelopment`. Signs like `/` and `&` are now deleted before the step that turned them into a hyphen. The comment above the code still promises a hyphen, and no test covers it.  Items that already have an address keep it. | Backend `CustomUrlServiceImpl.java:215`, `:240`, `:244`. Items with an address are skipped: `CustomUrlConsumer.java`, `processItemForCustomUrl`. Old and new rules replayed by [`address-rules.mjs`](address-rules.mjs), not run inside DSpace | **Nobody noticed.** Not in the description, the reviews or the tests |
| R2 | **Any server crash can now look like a duplicate address.** The page checks only for "error 500 and the address is not an ID", so an unrelated crash also says "Duplicate custom URL detected". | UI `item-page.component.ts:179`. The backend sends a plain 500 for a duplicate (`CustomUrlServiceImpl.java:159` throws `IllegalStateException`) | FrancescoMolinaro came close on 16 April: "we might need to improve the response" |
| R3 | **A small change deep in the core.** One line now keeps the server's error details for every failed request in the whole app, not only this page. No new test covers it. | UI `dspace-rest.service.ts:162`; the only spec files in the change are for the item page and the new error box | Not mentioned as a risk |
| R4 | **Bad addresses are still possible, and old ones are not repaired.** The Administer screen still accepts anything. The page now survives it. | Review by tdonohue, 15 April | Known and accepted |
| R5 | **The same rule now lives in two repos.** Change the allowed letters in one, and the other must follow. | UI `dso-route.utils.ts:23`, backend `CustomUrlUtils.java:31` | FrancescoMolinaro, 16 April, wanted to avoid it: "we don't duplicate the logic also on the front" |

Small things, never shown first: the new error box is listed twice in one file (`item-page.component.ts:78-79`), and a comment describes an old link (`custom-url-conflict-error.component.ts:39` says `/edit-items/…`, line 96 builds another).

## MUST READ

Only R1 and R2. R1, because it quietly changes what users get and nobody has agreed to it. R2, because it will send someone looking in the wrong place on a bad day.

## What to do next

- N1. Ask **AdamF42** whether gluing words together was intended.
- N2. Know that "Duplicate custom URL" may be a lie. When it shows up, check the server log first.

## Safe to skip

12 of the 24 files: 6 test files, the texts, 4 files that only pass the error list along (`request-error.model.ts`, `request.actions.ts`, `request.effects.ts`, `request.reducer.ts`), and the custom theme's copy of one import.

## Where it happened

| Part | Files | What |
|---|---|---|
| UI, item page | 9 (2 of them tests) | The new error box, the fallback to the long ID |
| UI, core: requests | 5 | Error details are kept. Used by the whole app |
| UI, core: addresses and breadcrumbs | 2 | The allowed letters, the fallback link |
| UI, texts | 1 | 7 new texts, and 1 that was missing |
| Backend, making and checking addresses | 3 | The shared rule, the new way of making addresses |
| Backend, tests | 4 | 12 new tests |

## When

31 March bug reported · 10 April backend change written · 13 April UI change started · 15 April review finds two holes · 17 April UI change grows to cover them · 20 April both merged
