// Fills an example workspace, so that the window has something true to show before it is used for real work.
//
//   node demo/seed.mjs <workspace-backend> <data file> <folder with the repositories>
//
// The repositories are clones of two open-source projects, DSpace and its website. What the pages say was read from
// their code. The issues, the plan, the notes and the unfinished branch are made up, and each one carries the tag
// "example". It goes through the same two doors as everybody else: `serve` for what Firda writes and `call` for what
// the AI writes, so rights and history are real. It refuses to run on a workspace that has something in it.
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { createInterface } from 'node:readline';
import path from 'node:path';

const [program, data, root] = process.argv.slice(2);
if (!root) throw new Error('usage: node demo/seed.mjs <workspace-backend> <data file> <folder with the repositories>');

const server = spawn(program, ['--data', data, 'serve'], { stdio: ['pipe', 'pipe', 'inherit'] });
const waiting = new Map();
createInterface({ input: server.stdout }).on('line', line => {
  const answer = JSON.parse(line);
  waiting.get(answer.id)?.(answer);
  waiting.delete(answer.id);
});
let next = 0;
/** Asks as Firda. */
const owner = (method, params) => new Promise((done, fail) => {
  const id = `seed-${process.pid}-${Date.now()}-${++next}`;
  waiting.set(id, answer => answer.error ? fail(new Error(`${method}: ${answer.error.message}`)) : done(answer.result));
  server.stdin.write(JSON.stringify({ jsonrpc: '2.0', id, method, params }) + '\n');
});
/** Asks as the AI. */
const ai = async (method, params) =>
  JSON.parse(execFileSync(program, ['--data', data, 'call', method, JSON.stringify(params)], { encoding: 'utf8' }));

if ((await owner('list', { kind: 'settings' })).length) throw new Error(`${data} is in use already.`);

/* ---------- settings and tags ---------- */
await owner('create', { title: 'Settings', fields: {
  kind: 'settings', root, branches: ['dspace-10_x', 'dspace-9_x', 'dspace-8_x'],
  read_since: Date.parse('2026-12-14T00:00:00') / 1000,
} });
for (const [title, color] of [['example', 'gray'], ['login', 'purple'], ['submission', 'blue'], ['search', 'green'], ['release', 'orange']])
  await owner('create', { title, fields: { kind: 'tag', color } });

/* ---------- wiki, by the AI ---------- */
const page = (title, parent, body, tags = []) =>
  ai('create', { title, body: body.trim(), fields: { kind: 'page', parent: parent?.id ?? null }, tags });
await page('Start here', null, `
This is an example. It shows two real open-source projects, so there is something to look at. Everything made up has the tag **example**.

## Five things to try

1. **Needs you**: open *Example: let a login token live 60 minutes*. It is risky, so it waits until you have read it.
2. **Changes**: open any change and look at **Where did it land?**, then at a file.
3. **Issues**: drag a card to another column. Open *Keep people logged in for an hour*: its changes in both projects are below the text.
4. **Wiki**: click **Edit** on this page, write something, and look at **History…**.
5. **Chat**: click **Connect opencode…**. It shows which files it writes before it writes them.

## Keys

| Key | What it does |
|---|---|
| Ctrl K | Search everything |
| Ctrl N, Ctrl Shift N | New issue, new page |
| Ctrl T | Today's note |
| Ctrl J | Show or hide the chat |
| Ctrl 1 to 6 | The pages on the left |
| Alt ← and Alt → | Back and forward |
`);
const home = await page('DSpace', null, `
DSpace is a library for research papers and data. Universities use it to store, describe and share their work.

| Part | What it is |
|---|---|
| \`ui\` | The website people see. Angular code that runs in the browser and asks the backend for data. |
| \`backend\` | The server. Java and Spring code that stores everything, checks rights and answers the website. |
| Database and Solr | Store the data, and find it again. |
`);
const fit = await page('How it fits together', home, `
The website never touches the database. It asks the backend, and the backend checks the rights first.

\`\`\`
Page → data service (ui/src/app/core/data) → REST address (dspace-server-webapp) → rules (dspace-api) → database, Solr
\`\`\`

## The parts

- **ui/src/app/core**: shared logic without screens: calling the backend, login state, caching, data models.
- **ui/src/app/shared**: reusable screen parts: forms, menus, lists, search boxes, upload.
- **backend/dspace-server-webapp**: the web layer. It receives requests and passes them to dspace-api.
- **backend/dspace-api**: the heart of the server: data, rules and background work.
`);
const login = await page('Login', home, `
The website sends the name and the password to the backend. The backend checks them and returns a token. The website sends that token with every next request.

1. [[ui:src/app/core/auth/auth.effects.ts]]: login starts here.
2. [[ui:src/app/core/auth/auth-request.service.ts]]: calls the \`authn\` address.
3. [[backend:dspace-server-webapp/src/main/java/org/dspace/app/rest/security/StatelessLoginFilter.java]]: answers \`POST /api/authn/login\`.
4. [[backend:dspace-api/src/main/java/org/dspace/authenticate/PasswordAuthentication.java]]: checks the person.

## How long someone stays logged in

Two settings have to fit together:

| Where | Setting | Default |
|---|---|---|
| [[ui:src/config/default-app-config.ts]] | \`timeUntilIdle\` | 15 minutes |
| [[backend:dspace/config/modules/authentication.cfg]] | \`jwt.login.token.expiration\` | 30 minutes |

When the website waits longer than the token lives, people are logged out in the middle of their work.
`, ['login']);
await page('Login methods', login, `
Each one is a class in \`backend/dspace-api/src/main/java/org/dspace/authenticate\`.

${['Password', 'LDAP', 'Oidc', 'Orcid', 'Saml', 'Shib', 'IP'].map(name => `- [[backend:dspace-api/src/main/java/org/dspace/authenticate/${name}Authentication.java]]`).join('\n')}
`, ['login']);
const licences = await page('Creative Commons licences', home, `
When someone submits an item, they can choose a licence. The list used to come from a web service of Creative Commons, which is deprecated. Now it comes from a file in the project.

- [[ui:src/app/submission/sections/cc-license/submission-section-cc-licenses.component.ts]]: the part of the form.
- [[backend:dspace-server-webapp/src/main/java/org/dspace/app/rest/repository/SubmissionCCLicenseRestRepository.java]]: the REST address.
- [[backend:dspace-api/src/main/java/org/dspace/license/CCLicenseConnectorServiceImpl.java]]: builds the list.
- [[backend:dspace/config/cc-license/cc-legal-tools.csv]]: the licences.

The backend no longer sends translated texts, so the website brings its own.
`, ['submission']);
const branches = await page('Release branches', home, `
A fix goes to \`main\` first and is then ported to \`dspace-10_x\`, \`dspace-9_x\` and \`dspace-8_x\`.

Open a change and look at **Where did it land?**. It compares the text on each branch, so a port counts even when its commit is a different one.
`, ['release']);
await page('Glossary', home, `
| Word | Meaning |
|---|---|
| Community | The top level of the library, such as a faculty. Holds collections. |
| Collection | A group of items inside a community. |
| Item | One published thing, such as a paper, with its details and files. |
| Bundle | A named group of files inside an item. |
| Bitstream | One file, such as a PDF. |
| EPerson | A user account. |
| Handle | A permanent link to an item. |
| Discovery | The search part of DSpace. It uses Solr. |
| Workflow | The review steps before an item is published. |
| Port | Bringing the same fix to an older release branch. |
`);

/* ---------- issues ---------- */
const issue = (by, title, status, more, body, tags = []) =>
  by('create', { title, body: body.trim(), fields: { kind: 'issue', status, ...more }, tags: ['example', ...tags] });
const cookie = await issue(owner, 'Check the login cookie settings on production', 'todo', { priority: 'high', repos: ['ui'] }, `
The cookie settings of the login token changed on 9 December (#6665). Compare them before and after the change on a server that uses https.

See [[${login.id}]].
`, ['login']);
const session = await issue(ai, 'Keep people logged in for an hour', 'review', { repos: ['ui', 'backend'] }, `
People who fill in a long form are logged out before they finish.

- [x] ui: wait 60 minutes
- [x] backend: a token that lives 60 minutes
- [ ] Read by Firda

Both values have to change together, see [[${login.id}]].
`, ['login']);
await issue(owner, 'Write a wiki page about search', 'todo', { repos: ['ui', 'backend'] }, `
Explain how an item gets into the search index, and who asks the index.
`, ['search']);
const slow = await issue(owner, 'Find out why the nightly test run is slow', 'doing', { priority: 'low', repos: ['backend'] }, `
Look at the three slowest test files first. Change nothing yet.
`);
await issue(ai, 'Make the sidebar links easier to click', 'done', { repos: ['ui'] }, `
The whole row can be clicked now (#6674).
`);
await issue(ai, 'Port the licence list to the release branches', 'backlog', { repos: ['ui', 'backend'] }, `
Look at **Where did it land?** of the change first. It may be there already. See [[${licences.id}]] and [[${branches.id}]].
`, ['submission', 'release']);

/* ---------- a plan that waits for an answer ---------- */
await ai('create', { title: 'Plan: measure the nightly tests', fields: { kind: 'plan', issue: slow.id }, tags: ['example'], body: `
**What changes:** nothing in the code. One run with a time for every test file.

1. Run the backend tests once with the times written to a file.
2. List the ten slowest files on a wiki page.
3. Suggest one fix for each of the three slowest, and wait for your answer.

**How it is checked:** the sum of the times has to be close to the time of the whole run.

**What could go wrong:** the run takes about as long as the nightly one and keeps four processor cores busy.
`.trim() });

/* ---------- notes, by Firda ---------- */
const note = (date, body) => owner('create', { title: '', body, id: `day-${date}`, fields: { kind: 'day' }, tags: ['example'] });
await note('2026-12-21', `Licence change is merged in both repos.\n\nLicence texts come from a file now, not from the Creative Commons web service. See [[${licences.id}]].`);
await note('2026-12-22', `Read how login works in both repos, [[${login.id}]].\n\nThe cookie settings changed this month. Ask: does the older release branch need it too?\n\n- [ ] look at [[${cookie.id}]]`);

/* ---------- unfinished work of a helper, over both repositories ---------- */
const git = (dir, ...args) => execFileSync('git', ['-C', dir, ...args], { encoding: 'utf8' });
const branch = `${session.id}-session-length`;
const work = [
  ['ui', 'src/config/default-app-config.ts', 'timeUntilIdle: 15 * 60 * 1000, // 15 minutes', 'timeUntilIdle: 60 * 60 * 1000, // 60 minutes', 'Example: wait 60 minutes before the login ends'],
  ['backend', 'dspace/config/modules/authentication.cfg', '#jwt.login.token.expiration = 1800000', 'jwt.login.token.expiration = 3600000', 'Example: let a login token live 60 minutes'],
];
for (const [repo, file, before, after, message] of work) {
  const main = path.join(root, repo), folder = path.join(root, 'worktrees', `${repo}-${branch}`);
  if (existsSync(folder)) continue;
  git(main, '-c', 'core.longpaths=true', 'worktree', 'add', '-q', '-b', branch, folder, 'main');
  const text = readFileSync(path.join(folder, file), 'utf8');
  if (!text.includes(before)) throw new Error(`${file} is not as expected.`);
  writeFileSync(path.join(folder, file), text.replace(before, after));
  git(folder, '-c', 'user.name=Example helper', '-c', 'user.email=helper@example.invalid', 'commit', '-q', '-am', message);
}
server.stdin.end();
console.log(`Ready: ${data}`);
