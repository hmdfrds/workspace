# Secrets and their details

31 December 2026, issue #925. "i also can keep like host, username and stuff right. maybe a db credentials. maybe login credentials. idk maybe more." How a password is kept, hidden and used is older (#169) and stands in the heads of `pkg/vault`, `pkg/secrets` and `pkg/command`.

```mermaid
flowchart LR
  F["orders-db<br/>password, encrypted<br/>host, port, user, plain"]
  F -->|"||•••• orders-db||"| N["a note: a click copies the password"]
  F -->|"PGPASSWORD=orders-db"| C["a command gets the password, and prints dots"]
  F -->|"PGHOST=orders-db.host"| C
  F -->|"secret.exe names"| A["the AI reads name, host, port and user"]
```

![The page Secrets with details, and the form behind Edit](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/secret-details.png?raw=true)

## What was decided

| Decision | Why | Not taken |
|---|---|---|
| One hidden value for each secret, and a list of plain details | a sign on a page, Copy and `SSH_ASKPASS=` each mean exactly one value | several hidden values, as 1Password and Bitwarden have them: each sign would have to say which one |
| Details are free names and values | "maybe more" needs no new code, and no secret ever has the wrong kind | fixed kinds. 1Password has [about twenty](https://support.1password.com/item-categories/); [Bitwarden](https://bitwarden.com/help/custom-fields/) and [pass](https://www.passwordstore.org/) let you name your own fields |
| "SSH", "Database" and "Login" only put empty rows there | nobody types "host" and "port" by hand, and an empty row is not saved | a kind in the file |
| A detail is taken with `secret.name`, a dot and its name | as [`op://vault/item/field`](https://www.1password.dev/cli/secret-reference-syntax/): when a server moves, the scripts stay as they are | writing the host into every script |
| Details are not hidden from the AI | without the host it has to ask, and asking is what this saves | |
| An address with a password in it is offered to be taken apart, by a button | databases hand out one long address. Apart, its host can be read and a tool gets the password alone. Some programs need it whole (`DATABASE_URL`), so it is never done by itself | taking it apart at once; reading the strange forms too (several servers, SQL Server's `;`) |
| The AI writes details with `secret.exe detail orders-db host=…`, and hears what stood there before | it can put back what it changed. It is refused where the value holds the password itself | a way through the window, which has to be open for it |
| One that reads like a password is pointed out, and still saved | it lies in the file as plain words. "password hint" is one too, so nobody is kept from it | hiding it by itself |

(Sources read on 31 December 2026.)

## When `||words||` in a text is a password

A line is read **once**, from left to right, and everybody who asks about a place of it looks into that one answer (`read_line`, [reader.blood](../../pkg/markdown/reader.blood), #1201): the page that draws it, the cells of a table, the vault, and whoever gives words to the AI. Until then five places asked at each `||` anew. They did not say the same, and a line of 100 KB was walked through for each sign again.

```mermaid
stateDiagram-v2
  [*] --> Nothing
  Nothing --> Open: two strokes that can begin
  Open --> Password: strokes that can only end
  Open --> Doubt: strokes that could begin one too
  Doubt --> Password: a name, a letter behind the next strokes, or the end of the line
  Doubt --> Doubt: later strokes of the same kind
  Open --> Said: a name or the end of the line, and nothing closed it
  Password --> Nothing
  Said --> Nothing: the page says it, the AI does not get it
```

**While you type.** If the caret stands between the two pairs in `||||`, typing the first letter must leave room for the next. The vault waits until the text or the position of the caret settles what the pairs mean.

**After you leave the line.** When a pair is still missing, [the edit waits in memory](saving.md) (#1110). **Go to line** puts the caret where the pair belongs. That can be before a word next to a saved name. Finishing or removing the entry lets the page save. Other pages need not wait.

**Code inside.** A backtick behind a space, with a word right behind it, begins a piece of code also in a password that is open; strokes in it close nothing. Any other backtick is a letter of the password.

**A link is no part of the line.** The wiki quotes code in the title of a link, and `"if (user == null ||"` begins no password there. So the walk goes over a link as the page does, and over a web address and a reason (`@blocked(…)`) too: no backtick in them begins code. Two things end that: a whole password in the link, which then is none (#422), and strokes in its words or its address, which can begin one that has no end yet or ends behind it: the debate for #1110 asks for this. The title is left out, and so are words that are only signs: `[||](ops.md#or)` names a sign of a language. The AI gets such a line only up to the strokes, as before.

**What a page keeps, or says to be open, others do not get.** They are cut off at it or before it. A test holds this for every line of up to five of the signs that matter, more than 60,000 lines. Whatever touches a name goes with it: it can be the rest of the same password.

Any sign may stand before a password. Only these say that it is none, and in doubt it is one, as #406 decided:

| | Example |
|---|---|
| a letter or a digit right before or behind it, except behind an option such as `-p` | `a\|\|b\|\|c`, `\|\|Name\|\|Role\|\|` |
| a space inside, next to one of the strokes | `a \|\| b` |
| the end of code before it: `)`, `]`, `}`, a quote that ends, a backslash, a third stroke | `f(a)\|\|b\|\|` |
| only signs between quotes | `first \|\|' '\|\| last` |
| the whole line has one relation of Mermaid's diagram of tables, between spaces or two names, and no other `\|\|` | `loan \|\|--o{ item` |
| it stands in code on a page. In words from outside it is one there too | `` `\|\|x\|\|` `` |

Chinese, Japanese, Korean, Thai and others put no space between a word and a password, so their letters beside it say nothing against it.

The name of a secret, `||•••• orders-db||`, is made of small letters, digits and `-`, and ends at anything else. So a name that is not finished never covers the password behind it. And no password reaches into a name: in `||Name:||x1||` only `x1` goes into Secrets, and the page says that the first `||` stands open: what is behind it stays on the page and in its file until somebody closes it, and the AI does not get it. Otherwise `Name:` took the sign of the new name away, and nobody got at `x1` from the page any more.

Until #1175 it was a list of signs that may stand before it, and each sign that was missing left a password in plain text.

**What it costs:** some words are taken for a password that are none. They go into Secrets, where they can be shown and copied. Ctrl+Z does not bring them back, for no step of it holds a password (`Page.put_name`). That is still the smaller harm: words in Secrets are found again, and a password that was missed stays in the history and is with the provider of the AI. Backticks around such words keep them as they are.

| | Example |
|---|---|
| a heading of Jira whose words end with a sign: `\|\|Name:\|\|x1\|\|` looks just the same and holds a password | `\|\|Done?\|\|Who?\|\|` |
| one in a script without spaces, or in Georgian and a few others that have them | `\|\|名前\|\|役割\|\|` |
| the operator `%\|\|%` of R twice in a line, and a norm in mathematics | `a %\|\|% b %\|\|% c`, `$\|\|p-c\|\|$` |
| an empty cell behind a sign in a table | `\|5%\|\|6%\|\|` |
| a relation of Mermaid with a name on one side only, or with `_` before it | `CAR }o--\|\|DRIVER`, `ORDER_\|\|--\|\|ITEM` |

Not every password is seen. What stands right before the strokes decides, and where that is the end of code it is read as code. Two that will stay so: `--` and `..` alone, and one that is written like the right side of a relation and has no end yet, `||--o{`. So look at the page: what was put away has its dots.

## Keeping the whole list

Moving a password out of a note involves two files. Keeping the password in the vault proves nothing about the change to the note. If the note cannot be checked after a refusal, the message leaves that result open. [History](wiki-history.md#the-rule-that-matters) can still recognise the change as yours.

[One reader](../../pkg/vault/file.blood) serves the list, each change and Undo ([#1212](https://github.com/hmdfrds/workspace/issues/1212)). Only the lists of former names and details may be absent. A name, including a former one, belongs to one secret. A detail has its own name within that secret. If a field cannot be kept, the file stays as it is. Renaming a secret does not require opening its value.

The same description writes the file. Each change compares the bytes that were read, including the difference between a missing file and an empty one. As for a page, an outside writer can still act between the last comparison and the move. If the disk says no, only the exact new bytes count as saved. If the result cannot be checked, the person hears that.

The person and the command both edit the entry they saw. The comparison includes the name, former names, the sealed value and the details in their order. It lives in memory. An identical entry written again is indistinguishable. A different entry may change without getting in the way.

A later reading for the screen cannot change what a click meant. Add still needs a free name when the clipboard answers. Replace needs the chosen entry. If only the details changed, the form shows what the file holds and a second Save is a new decision. A rename can go through with those details intact ([#925](https://github.com/hmdfrds/workspace/issues/925)). An address is taken apart only on the entry from which it came.

Undo of a change needs the entry exactly as that change left it. Only a confirmed local rename can carry the same Undo to a new name. A Save right after a local Replace waits for its answer. Undo of a deletion needs the name to be free and restores each former name that is still free ([#807](https://github.com/hmdfrds/workspace/issues/807)).

## When an agent needs a new secret

An agent can ask for one in [Secrets](../../pkg/secrets/request.blood) ([#1173](https://github.com/hmdfrds/workspace/issues/1173)). Only a person presses **Save** or **Generate and save**. A request leaves the page and the keys where they were. The menu says **Secrets (1)**. **Review request** stands in the title row: beside the field for a new name it looked like the button of that field, and it made the field shorter. In a narrow window it takes the place of the title, and in the narrowest it only says **Review**. There the button beside it says **Old passwords** from the start, so nothing moves when a request comes. It takes no keys: a space that somebody types would press it. It stands above the list of old passwords too. A page with a script cannot make or read a request ([why](pages.md#what-a-page-asks-of-workspace)).

```text
ws secrets request parcels enter host=shop.example user=desk
ws secrets request parcels generate
ws secrets status TICKET
```

The first two lines are alternatives. `enter` leaves the password to the person. `generate` makes it on this computer from 24 random bytes at approval. No value goes into the command or its answer. The name and details are visible. Keep passwords out of both. A password already given to an agent in ordinary text cannot be taken back.

| What the caller hears | What it knows |
| --- | --- |
| Running | One request is waiting for the person, or is being saved, with its ticket. Ask for this ticket again. |
| Done | The requested name was saved. This says nothing about a later change. |
| Refused | Nothing was saved, and why: the person refused it, the name is taken, another request waits, or what does not fit. |
| Unknown | Check Secrets. A missing receipt does not mean that the write failed. |

**Whether a name is free** is asked of the file each time. Until Secrets is opened for the first time the window knows no names. The agent would hear that the name is free, and the person would type a password for nothing (`State.asked`).

Each answer is a sentence, because whoever asks in a shell sees no status. A reason repeats nothing of the call: what does not fit can be a password.

**What an AI is told.** To look at the names first, then to ask for `generate` or `enter`, to tell the person that it waits in Secrets, and never to let the person write a password to it. Until #1173 it was told that they may write one in the chat between two `||`. That is true only of the chat in the window. An AI in a terminal passed it on, and it reads what is written to it. With the new words 81 of 81 answers were right, with Claude Haiku and Sonnet, and no command had a password in it ([trial](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1173-new-secret/agent.md)).

```mermaid
stateDiagram-v2
  [*] --> Waiting: an agent asks
  Waiting --> Open: Review
  [*] --> Open: Type a password
  Open --> Saving: Save, Enter, or Generate and save
  Open --> Waiting: another place, without the letters, or with those that the disk refused
  Open --> [*]: Cancel or Esc. One's own ends in another place too
  Saving --> Waiting: the disk says no, with the letters and the reason
  Saving --> [*]: saved, not certain, or the name is taken
```

**Save takes the form away**, as in Edit. A slow disk holds nobody: the page is there again, says what is being saved, and its list has the keys, after **Cancel** too. In the field for a new name a second Enter, or one that is still held down, would save the clipboard under the name that stands there. When the disk says no, what was typed is kept in the window: the page says why, and **Review request** (or **Review password**) opens the form with it, also after a look at another place. It does not open by itself, for by then somebody may be writing elsewhere. The other pages say above their words that it is not saved, until somebody has read that.

**Only other words take the decision back** (`State.input`): a letter, a deletion, a paste, **Clear**. A click, an arrow or a paste that fails leaves the words as they were decided, and the window goes on holding them. Before, each of these took the reason away, and then a close lost the password without a word. After a paste that failed there is no **Save** before the words are others: Enter would save those that the person wanted to replace.

**Esc refuses a request only from inside of its form**, and not from the chat or the menu. Blood gives a key to what has the keys and never to what lies around it, so the field, each button and the form have their own (`refuses` in `pkg/secrets/private.blood`), and a test walks through every stop of Tab. Where there is no field to type in, the form itself has the keys: on **Cancel** a second Enter on **Review request** would refuse it.

When somebody else took the name meanwhile, the request of an agent ends, and the agent chooses another one. A password that one types oneself stays, as after any refusal, for it may stand nowhere else: **Cancel** gives it up, and then it can have another name.

**At the close** a new password that was decided here counts like one in a page (#1095, [saving.md](saving.md)): the window waits until the vault has it. Refused, before the cross or after it, it says so with the reason, tries the same words again every two seconds, and has no "Close anyway". **Keep editing** leads back, and **Cancel** in Secrets gives it up. Words that were typed and never decided go with the window, as with Cancel. Tests: "Close in the same frame …" and "a password decided in Secrets …" in `app/leaving_tests.blood`.

One pending request. While it waits, a person cannot begin one of their own: the page says so, and **Cancel** makes room. Asking again with the same name, method and details returns its ticket. A different offer is refused while this one waits. The last 200 answers belong to this window only. Cancel or Esc discards the entry before Save and is the refusal that the agent hears about. Going to another place decides nothing: the letters are gone, and the request waits in the menu as before. A late press or clipboard answer for it has no say in a later decision. A lost answer, restart or unknown ticket is no reason to try again automatically.

**Type a password** uses the same [private field](../../pkg/look/masked.blood) without an agent. Type or paste one line. Keep spaces as entered. Only what ends the line behind a pasted password is left out, for a terminal copies it along. Enter saves. For a value with several lines use **Add from the clipboard** as before. The field draws dots. Its accessible description says whether it is filled. Blood 0.0.28 has no way to call it a password field, so a screen reader calls it a group; this was read in its code and not tried with one. It has no Copy, Cut or Undo, and takes no word from an input method. For those letters paste one line. Other fields keep their usual input. Paste and Save each check the request and edit they came from. Moving the selection and moving it back counts as a change.

The [worker](../../pkg/secrets/keeper.blood) writes the value and visible details together by the chosen name. An existing name or former name refuses the whole addition. It never turns into Replace. An uncertain write stays unknown even after a successful reading of the list.

[Two proposals and their objections](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1173-new-secret/design.md) · [Selection and delayed paste](https://github.com/hmdfrds/workspace-evidence/blob/f966da7bef0bd4afd3317c0b009824130f49a5b7/docs/design/trials/1173-new-secret/input.md) · [Windows password fields](https://learn.microsoft.com/en-us/dotnet/api/system.windows.forms.textbox.passwordchar?view=windowsdesktop-10.0#remarks) · [Why a password stays out of arguments](https://www.1password.dev/cli/reference/management-commands/item)

## A change that is not in the file yet

Details, a new name, a new value, a deletion, its Undo and a new secret from the clipboard ([#1325](https://github.com/hmdfrds/workspace/issues/1325)). A refused one went with the window when somebody closed it, and nobody was told. Now what a person decided, and the vault is not known to have, holds the window ([`going.blood`](../../pkg/secrets/going.blood)):

```mermaid
stateDiagram-v2
  [*] --> going: Save, Delete, Undo, or the clipboard answered
  going --> over: the file has it
  going --> form: refused, and it has a form
  going --> said: refused, and it has none
  form --> going: Save
  form --> over: Cancel
  said --> over: it was read, or the window closed with "Close anyway"
  over --> [*]
```

- **The program never tries such a change again by itself.** It was decided about an entry as it was seen. Somebody else can have changed it since, and a second try does not know whether the first one landed late. A new password is another thing: nobody else has it, and its name must be free, so that one is tried every two seconds ([#1354](https://github.com/hmdfrds/workspace/issues/1354): it does not know its own late first try yet).
- **One at a time for each entry,** under its old name and its new one: "db is still being saved." A second change would hear that somebody changed the entry, and that was we ourselves. Only a Save behind a Replace waits for its answer.
- **A form that comes back takes no keys.** A second Enter, or one that is still held down, would write over what nobody has read. It stands there with the reason until **Save** or **Cancel**, also over another page. When another form is open by then, it waits behind that one. **Edit** and **Delete** of its entry lead to it.
- **When the entry is another one by now,** the form keeps its words and takes the entry as it stands in the file. The next Save is a new decision. Only a password that was to be taken out of an address has to be pressed again, for it belonged to the old value.
- **At the close** the window says what was refused and why, and names everything that is not known to be in the vault. **Go to Secrets** puts the refused form in front, and a form or a new password that is being typed stays behind it. **Close anyway** gives up the change and nothing else: words of a page still hold the window. Without an answer it says after 1.2 seconds what it waits for, with **Keep editing** and **Close anyway**.
- **The pages are saved meanwhile,** once and then every two seconds, for the question can stand there for hours.
- After "Could not check" nobody says that it is not saved. Nobody knows.
- Accepted: a refused deletion, new value or Undo has no form. It is said on the page, and when that was one picture before the cross, the window goes. Its value is not kept either: copy it again.

Considered: to try again by itself as for a new password. It wrote over what another program had changed, and a late first try made the second one a conflict with ourselves. To wait for the flags of the pages (`app/kept.blood`): they ask for all files, and behind them the close cannot be taken back. VS Code saves, names what is left and offers to stay or to close anyway; it does not try again either (`workingCopyBackupTracker.ts`:112-187, 238-277, 1.151.1). [Three rounds with a critic](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/trials/1325-refused-detail/critic.md).

## What has to hold

| | Test |
|---|---|
| A damaged entry or a change during a save leaves the file alone | `pkg/vault/read_tests.blood` |
| An edit, a clipboard answer and Undo still belong to the entry that was chosen | `pkg/secrets/version_tests.blood` and `pkg/command/command_tests.blood` |
| Read damaged files and keep a complete detail, including unusual letters | `pkg/vault/odd_tests.blood` |
| A refused save and a lost answer after saving are told apart | `pkg/secrets/keeper_tests.blood` |
| Each change holds the window from the press to its answer, and a refused one until it was read | `pkg/secrets/going_tests.blood` and `app/leaving_tests.blood` |
| A form that comes back is saved by no Enter that was meant for another one | `pkg/secrets/going_tests.blood` |
| Nothing else of an entry begins while a change of it is on its way | `pkg/secrets/going_tests.blood` and `pkg/secrets/version_tests.blood` |
| In a small window nothing in the form is cut: "Cancel" and "Save" have a row of their own, the other buttons go on in the next one, and the name of a detail takes at most 30 % of its row (#1060) | `pkg/secrets/edit_tests.blood` |
| Nothing is written before Save, and nothing at all by Escape or by going elsewhere | `pkg/secrets/edit_tests.blood` |
| A request that comes, or waits, moves nothing and takes no key, above the old passwords too | `pkg/secrets/request_tests.blood` |
| A password that the disk refused is there again after Save, with the reason, also after going elsewhere | `pkg/secrets/request_tests.blood` |
| A click, an arrow and a paste that fails leave a refused password decided, and a close tries it again | `pkg/secrets/request_tests.blood` and `app/leaving_tests.blood` |
| A taken name is refused right after a start, and when the file got it since the last look | `app/secret_request_tests.blood` |
| Esc outside of the form, and a second Enter on the button that opens it, decide nothing | `app/secret_request_tests.blood` and `pkg/secrets/request_tests.blood` |
| What the disk refused is said above the other pages until it is read | `app/secret_request_tests.blood` |
| While a slow disk saves one, the page can be used and the agent hears that it is being saved | `pkg/secrets/request_tests.blood` and `app/secret_request_tests.blood` |
| Only a press on the form that is open now saves something, and an old clipboard answer changes nothing | `pkg/secrets/request_tests.blood` and `pkg/look/masked_tests.blood` |
| The password being typed is in no picture, and in nothing that a screen reader is told | `pkg/secrets/request_tests.blood` |
| A letter for the chat leaves the page that Lead shows on the screen, in Secrets too | `app/hands_tests.blood` |
| Undo brings back what the file held, also after the secret got another name | `pkg/secrets/edit_tests.blood` |
| Another name takes the details along | `pkg/secrets/edit_tests.blood` |
| What a command prints of a detail is not made dots: `5432` or `localhost` would vanish from every answer | `pkg/command/command_tests.blood` |
| No password waits in the form: an address is opened when it is needed, and again when it is saved | `pkg/secrets/edit_tests.blood` |
| What an AI wrote while the form was open is shown before it is written over | `pkg/secrets/edit_tests.blood` |
| An AI writes all the details of one call or none | `pkg/command/command_tests.blood` |
| An ordinary detail never gets the warning | `pkg/secrets/edit_tests.blood` |
