# Design round 1: eight ways to show what changed

Issue #3. Eight designers draw the same real change, each with a different idea. Firda picks. Nothing here is app code.

## Who it is for

Firda, a developer (Spring Boot and Angular) who barely looks at code any more, because AIs write it. The AIs then explain it in walls of text, which are boring, so they do not get read. Firda's words:

> "ai just tell like wall of texts which i too lazy to read cause it's booring and not fun and not optimized. i would like when it done. do update the visualization or something. or have like MUST READ. and like summary of stuff. if i want to read more i can expand."

> "the ai can play around the visualization and highlight it in realtime and make it fun and enjoyable to work"

> "i also would like to know like what teammate change. i can see it visually and i can ask ai to explain why and what. if theres problem. i will ask teammate directly"

> "maybe we can annotate in the visualization or something. idk if that good or not. i think its good since ai agent later can control and move and make thwir own visual there"

**The one test that matters:** look for a moment and know what changed, what is risky, and what to do next.

## What you draw

The change in [`docs/design/example/STORY.md`](../example/STORY.md): two teammates, two repos, one story. Use its facts, names and numbers. Never invent others. When you need a sentence in someone's mouth, quote what they really wrote, or make it clearly the AI's words.

Three boards, 1920×1080, full screen on a second monitor that is always on:

1. **You just pulled. You look up.** No AI has been asked anything. It shows four things: one sentence on what changed, the parts touched, MUST READ (R1 and R2), and **whether it was tested** (T1 and T2 in the story: a plain "tested" tick would mislead). Only plain facts. This is the board that has to work in one glance. **At most 120 words on the whole screen**, buttons and labels included.
2. **You opened the biggest concern (R1).** Now there is room: what it means for a real person, drawn if that helps, who to ask (N1), and a way to the code. R2 is one step away. Still not a wall: at most 220 words.
3. **You asked "why?" and the AI is showing you.** Freeze the moment in the middle: the AI is talking, pointing at the picture and marking it, and one visual it made itself is on screen. W1 to W4 are the content. Show how Firda takes over, and how a mark made by Firda looks different from one made by the AI. At most 220 words.

Board 1 must lead to board 2, and board 2 to board 3, by something visibly clickable.

## Rules that do not bend

- **MUST READ is unmissable**, holds only R1 and R2, says the risk straight, and no AI can hide it. On an ordinary day with nothing in it, it is not there at all.
- **"They wrote this" and "AI's guess" are never confused.** W1 to W3 were written by people, W4 is a guess. A colour alone is not enough of a difference.
- **Nobody has raised R1 or R2 yet.** The screen should make that clear without shouting. And R2 only matters where a site has switched it on. Leaving that out would be a false alarm.
- **Cozy, chill, a little dry humour, never formal, never trying hard.** Mood: Frieren, Stardew Valley, Campfire Cooking in Another World, Delicious in Dungeon, Omniscient Reader. Draw your own things: no characters, logos or art from those works. A joke never sits on a risk.
- **No points, levels, streaks or rewards.** It is a look, not a game.
- **Plain words.** No file paths on board 1. Explain "custom URL" as a web address. The words must still make sense in a formal theme, because themes never change words: so "MUST READ", not "A dragon stirs".
- **It has to be real.** Everything on the screen must be something software could draw from any change, not a painting that only fits this one. In your notes, say how it copes with a one-line change, a change of 900 files, one repo instead of two, and a day with nothing risky.
- **Light and always on.** Calm to have in the corner of your eye for eight hours. Movement only when something happened.

## Look

- Each design commits to one clear look that belongs to its idea. The eight must not look like eight colour schemes of one page.
- Avoid what every AI draws: cream paper with a serif headline and a terracotta accent, purple gradients, glowing glass cards, rows of identical rounded cards with an icon on top, a coloured stripe down the left side of a card, and emoji.
- Real typography: at most two font families, from Google Fonts. Real drawing: inline SVG, made with care. A cozy scene drawn badly is worse than no scene.
- Text at least 14 px, contrast at least 4.5 to 1.

## How to make it

- Files: `docs/design/round-1/<your-key>/1.html`, `2.html`, `3.html` and `notes.md`. Write nowhere else.
- Each board is one plain HTML file: a `<title>`, at most one Google Fonts `<link>` tag, one `<style>`, and one root `<div>` of exactly 1920×1080 with everything inside it. No scripts, no `<img>`, no outside files, no `{{` or `}}`. Boards link to each other with `<a href="2.html">`. Real `<button>` and `<a>` for things you can click. Quote every attribute and close every element.
- Movement is fine where it helps, as CSS animation, with a `prefers-reduced-motion` rule. Whether Firda wants any is still an open question, so the board must be complete standing still.
- Run `node tools/design/look.mjs docs/design/round-1/<your-key> <your picture folder>`. It takes the pictures, counts the words and lists faults. **Open the pictures and look at them**, the small `-glance` ones too. Improve and repeat, at least three times. The tool cannot see ugly, crowded or confusing. You can.
- `notes.md`, at most one page: the idea in two sentences, how it copes with the four cases above, what would be hard to build in a Rust app with gpui (it draws boxes, text, images, paths and simple animation, no CSS or browser), and **up to three features you propose**, each with why it helps and what it costs. New ideas are wanted, drawn on the boards where they fit, and marked as proposals in the notes.

## How it is tested

- **Test readers** see only the pictures. They get the glance picture of board 1 first, then the full boards, and say what changed, what is risky and what to do next. Someone who has not seen the designs scores the answers against STORY.md.
- **Two judges** look at all eight: one as the person who lives with it every day, one as the person who has to build it.
- AI readers are only a stand-in. They never get bored, which is the very thing we need to know. So the scores catch designs that hide something, and Firda decides which one feels right.

## Why it is done this way

| Question | Answer |
|---|---|
| What cannot move? | One glance, honest risks, Firda decides, always on, and nothing drawn that data could not draw. |
| What would break this on day one? | Eight designs that all score well because they print the answers as text. Hence the word limits and the unreadably small glance picture. |
| How do others test this? | Showing a design for a few seconds and asking what people remember is a known method, the "five-second test". Shrinking the picture is our stand-in for the few seconds, because an AI cannot look briefly. |
| Simplest version that works? | One round of drawing, one reading, no redraws. Only what Firda picks gets a second round (#5). |
| Limits chosen by feel | 120 and 220 words, 14 px and a third of the size for the glance. They are guesses, to be adjusted after round 1. |
