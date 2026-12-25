// First usable map (tavern#55, #63): answers the page's questions from git. A trial, not the product.
//
//   node server.mjs [folder with projects]      then http://127.0.0.1:4777
//
// It only reads. Every answer comes from git, never from a path the page sends, so ignored files (keys, .env) stay out.
import { execFile } from "node:child_process";
import { createServer } from "node:http";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const here = dirname(fileURLToPath(import.meta.url)), root = process.argv[2] ?? dirname(dirname(here)), port = 4777;
const run = promisify(execFile);
// --no-optional-locks: looking must never get in the way of an AI that is committing in the same folder.
const git = async (at, ...args) => (await run("git", ["--no-optional-locks", "-C", at, "-c", "core.quotepath=off", ...args], { maxBuffer: 1 << 28, windowsHide: true })).stdout;
const projects = () => readdirSync(root, { withFileTypes: true }).filter(d => d.isDirectory() && existsSync(join(root, d.name, ".git"))).map(d => d.name);
const days = v => (["1", "7", "30"].includes(v) ? v : "7");
const id = v => { if (!/^[0-9a-f]{7,64}$/.test(v ?? "")) throw new Error("not a commit"); return v; };

/** Runs `job` for all, four at a time: a project here can have dozens of worktrees, and this PC must stay cool. */
const each = async (all, job) => { const out = [], left = [...all.entries()]; await Promise.all([1, 2, 3, 4].map(async () => { for (let n; (n = left.shift());) out[n[0]] = await job(n[1]).catch(() => null); })); return out.filter(Boolean); };

const worktrees = async at => (await git(at, "worktree", "list", "--porcelain")).split("\n\n").filter(Boolean).map(w => ({ path: w.match(/^worktree (.*)$/m)[1], branch: w.match(/^branch refs\/heads\/(.*)$/m)?.[1] ?? "no branch" })).filter(w => existsSync(w.path));
const open = async w => {
  const parts = (await git(w.path, "status", "--porcelain=v1", "-z", "--untracked-files=all")).split("\0"), files = [];
  for (let i = 0; i < parts.length; i++) if (parts[i]) { files.push(parts[i].slice(3)); if (/^[RC]/.test(parts[i])) i++; } // a rename is followed by its old name
  return { branch: w.branch, tree: basename(w.path), files };
};

const answers = {
  projects: () => each(projects(), async name => ({ name, changes: +(await git(join(root, name), "rev-list", "--count", "--since=7 days ago", "--branches")) })),
  files: async at => (await git(at, "ls-files", "-z")).split("\0").filter(Boolean),
  changes: async (at, q) => (await git(at, "log", "--branches", "--no-merges", `--since=${days(q.get("days"))} days ago`, "--max-count=400", "--name-only", "-z", "--format=%x01%H%x02%an%x02%ct%x02%s%x02")).split("\x01").slice(1).map(c => { const [hash, who, when, title, files] = c.split("\x02"); return { hash, who, when: +when, title, files: files.split("\0").map(f => f.trim()).filter(Boolean) }; }),
  now: async at => (await each(await worktrees(at), open)).filter(w => w.files.length),
  code: async (at, q) => ({ text: (await git(at, "show", `HEAD:${q.get("file")}`)).slice(0, 400_000) }),
  diff: async (at, q) => {
    if (q.get("commit")) return { text: (await git(at, "show", "--format=", "--patch", id(q.get("commit")), "--", q.get("file"))).slice(0, 400_000) };
    const w = (await worktrees(at)).find(w => basename(w.path) === q.get("tree")); if (!w) throw new Error("no such worktree");
    return { text: (await git(w.path, "diff", "HEAD", "--", q.get("file"))).slice(0, 400_000) };
  },
};

createServer(async (ask, reply) => {
  const url = new URL(ask.url, `http://127.0.0.1:${port}`);
  const send = (code, type, body) => reply.writeHead(code, { "content-type": `${type}; charset=utf-8`, "cache-control": "no-store" }).end(body);
  // Only this PC's own page may ask; another website open in the browser may not.
  if (ask.headers.host !== `127.0.0.1:${port}` || ask.method !== "GET") return send(403, "text/plain", "no");
  if (url.pathname === "/") return send(200, "text/html", readFileSync(join(here, "map.html")));
  const answer = Object.hasOwn(answers, url.pathname.slice(5)) && answers[url.pathname.slice(5)], name = url.searchParams.get("project");
  if (!answer || (name !== null && !projects().includes(name))) return send(404, "text/plain", "not here");
  try { send(200, "application/json", JSON.stringify(await answer(name && join(root, name), url.searchParams))); }
  catch (problem) { send(500, "application/json", JSON.stringify({ problem: String(problem.stderr || problem.message).slice(0, 400) })); }
}).listen(port, "127.0.0.1", () => console.log(`Map of ${root}: http://127.0.0.1:${port}`));
