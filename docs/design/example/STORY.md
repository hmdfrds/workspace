# The example change, and what a good explanation of it says

One real change that every design in round 1 draws. This page is both the content the designers use and the answer key the test readers are scored against (issue #2).

- **UI:** [DSpace/dspace-angular#5475](https://github.com/DSpace/dspace-angular/pull/5475), merged as `a2e5efe0`, 17 files, +526 −25, by FrancescoMolinaro.
- **Backend:** [DSpace/DSpace#12281](https://github.com/DSpace/DSpace/pull/12281), merged as `ed3c1c54`, 7 files, +363 −13, by AdamF42.
- Both are BSD-3-Clause. Line numbers below are at those two commits. Get the changes with `gh pr diff 5475 -R DSpace/dspace-angular` and `gh pr diff 12281 -R DSpace/DSpace`.
- The day is **20 April 2026**. You just pulled.

DSpace is a website where universities keep papers, theses and data. Each of those is an "item". An item can have its own readable web address, like `/items/smith-john`, instead of a long ID.

## In one sentence

A bad web address no longer leaves you guessing: with odd letters the item opens anyway, and when two items share an address, they still do not open, but the page says why and shows what to fix.

## What changed

| | Fact | Proof |
|---|---|---|
| F1 | **Two items share an address:** the page used to say only "Error fetching item". Now it says the address is taken twice, lists the items it finds, and gives logged-in people a link to fix them. **The items still do not open until someone fixes one.** (The item's "full" page still shows only the old message.) | UI `custom-url-conflict-error.component.html:1-27`, `en.json5:1984`, `:1988` "the item cannot be displayed" |
| F2 | **An address with letters outside a to z** (é, Arabic, Cyrillic, Chinese): the page used to load forever. Now it opens under the item's long ID, with a warning. | UI `item-page.resolver.ts:85-105`. The old behaviour: "infinite loading state", [dspace-angular#5337](https://github.com/DSpace/dspace-angular/issues/5337) |
| F3 | **Saving an edit that has mistakes** now shows which part is wrong. It used to just refuse. | UI `dspace-rest.service.ts:162` keeps the server's error list, `submission-objects.effects.ts:181` reads it |
| F4 | **Backend:** the rule for allowed letters moved to one shared place. The rule itself is the same. | Backend `CustomUrlUtils.java:31`, same pattern as the line removed from `CustomUrlValidator.java` |
| F5 | **Backend:** the way an address is made from a title changed. See R2. | Backend `CustomUrlServiceImpl.java:240` |

The two halves belong together: UI and backend, merged 7 seconds apart on 20 April.

## Was it tested?

- **T1. Yes.** tdonohue tried all of it by hand. nwoodward tried the first version of the UI, before the parts for odd letters and saving were added. There are 25 new automatic tests (13 UI, 12 backend), and every check was green.
- **T2. But not the two things in MUST READ.** No test touches either of them: `item-page.component.spec.ts` never reaches the new check (its older error 500 test is about something else), and none of the backend's test titles has a sign like `/` or `&` inside a word.

## Why

**They wrote this:**

- **W1. Both bugs were release blockers.** For shared addresses: it "must be resolved prior to 10.0" ([#5078](https://github.com/DSpace/dspace-angular/issues/5078)). For odd letters: "it breaks ability to access the item (for non-Admin users)" ([tdonohue, 31 March](https://github.com/DSpace/dspace-angular/issues/5337#issuecomment-4164098641)).
- **W2. The team chose to forbid odd letters on 9 April.** The bug report wanted such addresses to work. The team decided to allow Latin letters only, "for now" ([tdonohue, 9 April](https://github.com/DSpace/dspace-angular/issues/5337#issuecomment-4216058928)).
- **W3. The UI half grew because of the backend half.** On 15 April tdonohue tested the backend and found "you don't get a nice error message", and that in the Administer screen "there is no validation" ([review](https://github.com/DSpace/DSpace/pull/12281#pullrequestreview-4117071561)). On 17 April FrancescoMolinaro added both fixes to the UI change. That is why one UI change does three things.

**The AI's guess, and it must be labelled as one:**

- **W4. The glued words in R2 were probably not meant.** For it: the description of the code still promises a hyphen (`CustomUrlServiceImpl.java:215`). Against it: the comment right above the new step lists exactly what it keeps, and signs are not on the list (`:238-239`). Only AdamF42 knows.

## What to be careful about

First the two that need a person to decide something. The rest is good to know.

| | Concern | Proof | Said by |
|---|---|---|---|
| R1 | **The page can blame the wrong thing.** If the server crashes for any other reason while opening a readable address, visitors also read "Duplicate custom URL detected". Someone will then hunt for a duplicate that does not exist. | UI `item-page.component.ts:179` checks only for "error 500, and the address is not an ID". The backend answers a real duplicate with that same plain 500: `CustomUrlServiceImpl.java:159` throws `IllegalStateException` | **Nobody mentioned it** |
| R2 | **New addresses can glue words together.** "Input/Output models" became `input-output-models` before and becomes `inputoutput-models` now. "Research&Development" becomes `researchdevelopment`. Signs like `/` and `&` are now deleted before the step that turned them into a hyphen. Items that already have an address keep it. **Only matters where a site has switched on automatic addresses. They are off by default.** | Backend `CustomUrlServiceImpl.java:215`, `:240`, `:244`; `CustomUrlConsumer.java:163-167`; `dspace/config/dspace.cfg:1081-1093`. Old and new rules replayed by [`address-rules.mjs`](address-rules.mjs), not run inside DSpace | **Nobody mentioned it** |
| R3 | **Bad addresses can still be made.** The Administer screen still accepts odd letters and duplicates. The team chose to explain the problem instead of blocking it. | [tdonohue, 9 April](https://github.com/DSpace/dspace-angular/issues/5078#issuecomment-4216088464): "validation cannot be easily added" | Known and accepted |
| R4 | **The list of clashing items can be off.** The page searches in a looser way than the backend does, so it may list `smith-john-1` next to `smith-john`, and miss a private item. | UI `custom-url-conflict-error.component.ts:84`, backend `CustomUrlServiceImpl.java:146`. Read from the code and the search settings (`dspace/solr/search/conf/schema.xml:68`, `:348`), not run | Nobody mentioned it |
| R5 | **The same rule now lives in two repos.** Change the allowed letters in one, and the other must follow. | UI `dso-route.utils.ts:23`, backend `CustomUrlUtils.java:31` | FrancescoMolinaro wanted to avoid it: "we don't duplicate the logic also on the front" ([16 April](https://github.com/DSpace/dspace-angular/pull/5475#issuecomment-4260839166)) |
| R6 | **A small change deep in the core.** Every failed request in the whole app now keeps the server's full reply in a field meant for a list of errors. Today's reader of that field copes. The next one may not. | UI `dspace-rest.service.ts:162`, `parseSectionErrors.ts:16` | Nobody mentioned it |

Small things, never shown first: the save message always blames "mandatory fields", whatever the mistake (`en.json5:5784`). Logged-in people without edit rights still get the fix links and then a refusal. The new error box is listed twice in one file (`item-page.component.ts:78-79`).

## MUST READ

R1 and R2, nothing else, because each one needs a person to decide something. Nobody has raised them and no test covers them. R3 to R6 are there when you open more.

## What to do next

- **N1. Ask FrancescoMolinaro** whether the backend could say "duplicate" in its answer, so the page does not have to guess. Until then, when "Duplicate custom URL" shows up, look at the server log first.
- **N2. Ask AdamF42** whether gluing words together was meant.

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

3 February, shared addresses reported · 31 March, odd letters reported · 9 April, the team decides · 10 April, backend change written · 13 April, UI change started · 15 April, review finds two holes · 17 April, UI change grows to cover them · 20 April, both merged
