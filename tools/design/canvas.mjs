// Turns finished design boards into the files of one Design canvas, so Firda can look at them and comment (issue #3).
//   node tools/design/canvas.mjs <plan.json> <folder with one folder per design> <output folder>
// plan.json: {"title", "at": ISO time, "rows": [{"key", "name", "note"}]}, one row per design, best first. Each design folder holds
// 1.html, 2.html, ... The format is the Design type's own (its SKILL.md and format.md, read 2026-12-23). Test: canvas.test.mjs.
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { SIZE, sourceFaults } from "./look.mjs";

const GAP = 80;          // between boards in a row, and
const ROW_GAP = 460;     // between rows: room for the row's big title, which must sit at least 223 px above its boards
const STICKY = 640;      // the short note left of each row

const pick = (html, re, what) => { const m = html.match(re); if (!m) throw new Error(`no ${what}`); return m[1].trim(); };

/** One plain HTML board as a canvas board. `rename` maps "2.html" to the file it becomes on the canvas. */
export function toBoard(html, rename) {
  const faults = sourceFaults(html); if (faults.length) throw new Error(faults.join("; "));
  const title = pick(html, /<title>([\s\S]*?)<\/title>/i, "<title>");
  const style = pick(html, /<style>([\s\S]*?)<\/style>/i, "<style>");
  const fonts = [...html.matchAll(/<link\b[^>]*href="https:\/\/fonts\.googleapis\.com\/css2[^"]*"[^>]*>/gi)].map((m) => m[0]);
  const body = pick(html, /<body[^>]*>([\s\S]*)<\/body>/i, "<body>").replace(/<!--[\s\S]*?-->/g, "")
    .replace(/href="(?:\.\/)?(\d+\.html)"/g, (_, f) => { const to = rename(f); if (!to) throw new Error(`links to ${f}, which does not exist`); return `href="${to}"`; });
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>${title}</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
${fonts.join("\n")}
<style>
${style}
</style>
</helmet>
${body}
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":${SIZE.width},"height":${SIZE.height}}}'>
class Component extends DCLogic {
  renderVals() { return {}; }
}
</script>
</body>
</html>
`;
}

export async function build(plan, from, to) {
  const index = { v: 3, createdOnFiles: { v: 1, at: plan.at }, title: plan.title, launch: { view: "canvas" }, pages: [], boards: {}, order: [], notes: {}, designSystems: [] };
  await mkdir(join(to, "project"), { recursive: true });
  for (const [row, { key, name, note }] of plan.rows.entries()) {
    const files = (await readdir(join(from, key))).filter((f) => /^\d+\.html$/.test(f)).sort((a, b) => parseInt(a) - parseInt(b));
    const nameOf = (f) => !files.includes(f) ? null : row === 0 && f === files[0] ? "Main.dc.html" : `${key}-${parseInt(f)}.dc.html`; // the canvas opens on Main
    const y = row * (SIZE.height + ROW_GAP);
    for (const [col, f] of files.entries()) {
      const html = await readFile(join(from, key, f), "utf8"); const path = nameOf(f);
      let board; try { board = toBoard(html, nameOf); } catch (e) { throw new Error(`${key}/${f}: ${e.message}`); }
      await writeFile(join(to, "project", path), board);
      index.boards[path] = { x: col * (SIZE.width + GAP), y, w: SIZE.width, h: SIZE.height, title: `${name}, ${parseInt(f)}`, is_interactive: true };
      index.order.push(path);
    }
    index.notes[`title-${key}`] = { x: 0, y: y - 280, text: `${row + 1}. ${name}`, kind: "title1", maxW: SIZE.width };
    if (note) index.notes[`note-${key}`] = { x: -STICKY - GAP, y, w: STICKY, text: note, size: "l", fill: "gray" };
  }
  await writeFile(join(to, "project", "canvas.json"), JSON.stringify(index, null, 1));
  return index;
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const [plan, from, to] = process.argv.slice(2);
  if (!to) { console.error("usage: node canvas.mjs <plan.json> <designs folder> <output folder>"); process.exit(2); }
  const index = await build(JSON.parse(await readFile(plan, "utf8")), resolve(from), resolve(to));
  console.log(`${index.order.length} boards written to ${resolve(to)}`);
}
