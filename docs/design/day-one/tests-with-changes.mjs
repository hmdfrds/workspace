// Day-one check for #55: how many merged changes bring something that can be run on the old and the new version?
// A change counts as "can show a difference" only if it adds or edits a check (an assertion line) in a test file.
// Read only: git log on local clones. Usage: node tests-with-changes.mjs <count> <repo>...
import { execFileSync } from "node:child_process";
const [count, ...repos] = process.argv.slice(2);
const git = (repo, ...a) => execFileSync("git", ["-C", repo, ...a], { encoding: "utf8", maxBuffer: 1 << 30 });
const isTest = f => /(^|\/)src\/test\/|\.spec\.ts$|(^|\/)cypress\//.test(f);
const isCode = f => /\.(java|ts|html|scss|xml|sql|cfg|yml|yaml)$/.test(f) && !isTest(f);
const isAssert = l => /\b(assert\w*|expect|verify|andExpect|isEqualTo|should)\s*\(/.test(l);
for (const repo of repos) {
  const heads = git(repo, "log", "--first-parent", "--merges", "-n", count, "--format=%H %cs").trim().split("\n");
  const r = { merges: heads.length, withCode: 0, withTestFile: 0, withCheck: 0, withRemovedCheck: 0 };
  const examples = [];
  for (const line of heads) {
    const [h] = line.split(" ");
    const files = git(repo, "diff", "--name-only", `${h}^1`, h).trim().split("\n").filter(Boolean);
    if (!files.some(isCode)) continue;
    r.withCode++;
    const tests = files.filter(isTest);
    if (!tests.length) continue;
    r.withTestFile++;
    const d = git(repo, "diff", "-U0", `${h}^1`, h, "--", ...tests).split("\n");
    const add = d.filter(l => /^\+[^+]/.test(l) && isAssert(l)).length, del = d.filter(l => /^-[^-]/.test(l) && isAssert(l)).length;
    if (add) { r.withCheck++; if (examples.length < 4) examples.push(h.slice(0, 9) + " +" + add + " " + git(repo, "log", "-1", "--format=%b", h).trim().split("\n")[0].slice(0, 90)); }
    if (del) r.withRemovedCheck++;
  }
  console.log(repo.split("/").pop(), heads.at(-1).split(" ")[1], "to", heads[0].split(" ")[1], JSON.stringify(r),
    `=> ${Math.round(100 * r.withCheck / r.withCode)} % of the changes to code bring a new or edited check`);
  examples.forEach(e => console.log("   ", e));
}
