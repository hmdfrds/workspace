# Trial: what came in two weeks (section 11 of the design)

## What was asked

````
# When you are asked what came

Let helpers read the difference of every change that is named, not only its title: `git -C <folder> show <commit>`, for a merge `git -C <folder> diff <commit>^1 <commit>`. Changes that only touch lock files or translations need no reading. Then answer:

1. First what the person must know: it breaks something, it changes who may do what, it changes or deletes data, somebody has to do a step by hand, or a setting is needed. One line each: what was before and what is now.
2. Then in one or two sentences what else is different. Do not list the changes, the person has the list.
3. Every line links to its change: `[Keep drafts for 30 days](Changes/backend/74c0e88c1a2b)`.
4. A reason only when the commit says it, and then with "they wrote". No guesses.
5. When some could not be read, say how many. Never say that the rest is safe.

Seven lines at most.

# The message

What came from others since 7 December, and what should I know?
- backend, dspace-main-history: 40e4c5bf Require Maven 3.9 as minimum version (bram-atmire)
- backend, dspace-main-history: c8c93575 Bump the build-tools group across 1 directory with 13 updates (dependabot[bot])
- backend, dspace-main-history: 3dd8bacc Fix code flagged by Error Prone 2.53 (ImpossibleNullComparison, CompareToZero) (bram-atmire)
- backend, dspace-main-history: 74c0e88c Use a readonly context for some GET API request (Toni Prieto)
- backend, dspace-main-history: e07758d1 Merge tag 'dspace-10.2' (Tim Donohue)
- backend, dspace-main-history: d3d97a65 Merge tag 'dspace-9.5' (Tim Donohue)
- backend, dspace-main-history: 244c8a06 Merge tag 'dspace-8.6' (Tim Donohue)
- backend, dspace-main-history: 1937b976 Add additional validation to Solr queries to escape chars and reject local params (Mario Lukac)
- backend, dspace-main-history: 57e75207 Cleanup how proxy headers are parsed by Spring/Tomcat (Mario Lukac)
- backend, dspace-main-history: 7dd62bfe OIDC email_verified check, strict default (Kim Shepherd)
- backend, dspace-main-history: 1a00b5a5 Fix validation `bulk-access-control` script's `-u` parameter (Juraj Roka)
- backend, dspace-main-history: b6b058fd Ensure Shibboleth & OIDC endpoints only respond when enabled. (Juraj Roka)
- backend, dspace-main-history: 0c9618d7 Patch `solr-core-management` script's `-d` parameter to provide extra validation (Vincenzo Mecca)
- backend, dspace-main-history: 815d10d9 Harden delete operation for qaevents (Eike Martin Löhden)
- backend, dspace-main-history: 0a17b10f Clean up to RequestItemService (Kim Shepherd)
- backend, dspace-main-history: 9d74a6f2 Fix data handling in the HAL Browser (nwoodward)
- backend, dspace-main-history: 3de7ed11 Normalize ORE crosswalk host checks and check resolved addresses (bram-atmire)
- backend, dspace-main-history: f2b22471 Harden WorkspaceItem replace operation for Collections (Eike Martin Löhden)
- backend, dspace-main-history: 696315ef Fix bug in how `curate` script parses the `-i` param (bram-atmire)
- ui, dspace-angular-main-history: dcf07a47 Add Japanese translations for process and quality-assurance sections (bram-atmire)
- ui, dspace-angular-main-history: 080c62e6 Add Japanese translations for form, resource-policies and bitstream sections (bram-atmire)
- ui, dspace-angular-main-history: 19d0c0b9 Add Japanese translations for the admin section (part 2) (bram-atmire)
- ui, dspace-angular-main-history: 31284a79 Translate the item section into Japanese (yuk1-kondo)
- ui, dspace-angular-main-history: f3c3a435 Translate the first half of the admin section into Japanese (yuk1-kondo)
- ui, dspace-angular-main-history: 6f20405f Bump semver from 5.7.2 to 5.7.3 (dependabot[bot])
- ui, dspace-angular-main-history: a0335848 Merge tag 'dspace-10.2' (Tim Donohue)
- ui, dspace-angular-main-history: 97348ac3 Merge tag 'dspace-9.5' (Tim Donohue)
- ui, dspace-angular-main-history: 5f6425d9 Merge tag 'dspace-8.6' (Tim Donohue)
- ui, dspace-angular-main-history: fc79bd68 Update of isbot to version 5.2.5 (Sascha Szott)
- ui, dspace-angular-main-history: ea3a99a9 Expand clickable area of admin sidebar links (Jesiel Viana)
- ui, dspace-angular-main-history: 29eb8860 build(deps): bump korthout/backport-action from 4.7.0 to 5.0.0 (dependabot[bot])
- ui, dspace-angular-main-history: 5ad5204c build(deps): bump toshimaru/auto-author-assign from 3.1.0 to 3.1.1 (dependabot[bot])
- ui, dspace-angular-main-history: 3fbb99e6 build(deps): bump cypress-io/github-action from 7.4.7 to 7.4.10 (dependabot[bot])
- ui, dspace-angular-main-history: fa45ebc3 build(deps-dev): bump yaml from 2.9.0 to 2.9.1 (dependabot[bot])
- ui, dspace-angular-main-history: 682e9898 build(deps): bump bootstrap from 5.3.8 to 5.3.9 (dependabot[bot])
- ui, dspace-angular-main-history: 80b34cbd build(deps-dev): bump sass from 1.106.1 to 1.108.2 in the sass group across 1 directory (dependabot[bot])
- ui, dspace-angular-main-history: a90ef790 build(deps-dev): bump postcss from 8.5.31 to 8.5.34 in the postcss group across 1 directory (dependabot[bot])
- ui, dspace-angular-main-history: 1c05a98a build(deps-dev): bump the eslint group with 4 updates (dependabot[bot])
- ui, dspace-angular-main-history: b031aa52 build(deps-dev): bump cross-spawn from 7.0.6 to 7.1.2 (dependabot[bot])
- ui, dspace-angular-main-history: 61127b4d build(deps): bump http-proxy-middleware from 2.0.11 to 2.0.12 (dependabot[bot])
- ui, dspace-angular-main-history: ecd4f283 Update Spanish translations (Alejandro Labrada Jiménez)
- ui, dspace-angular-main-history: 11456dc8 Translate the menu and navigation sections into Japanese (yuki.k)
- ui, dspace-angular-main-history: 63da7d5a Translate the item edit section into Japanese (yuk1-kondo)
- ui, dspace-angular-main-history: 0199d3be Translate the import-external and workflow task strings into Japanese (yuk1-kondo)
- ui, dspace-angular-main-history: fc48b29d Translate the remaining submission section strings into Japanese (yuk1-kondo)
- ui, dspace-angular-main-history: b6a9b06f Translate the submission describe, upload and license section strings into Japanese (yuk1-kondo)
- ui, dspace-angular-main-history: fde74ac1 Translate the person and ORCID sections into Japanese (yuki.k)
- ui, dspace-angular-main-history: 9d14a5ed Translate the search section into Japanese (yuk1-kondo)
- ui, dspace-angular-main-history: fe98e679 Translate the browse and community sections into Japanese (yuki.k)
- ui, dspace-angular-main-history: 36e10182 Translate the collection section into Japanese (yuki.k)
- ui, dspace-angular-main-history: f9ce56ff Fix submission e2e test on main: remove deposit request wait (bram-atmire)
- ui, dspace-angular-main-history: 8aad1565 Fix flaky submission e2e test: fill in the required type and verify the deposit (bram-atmire)
- ui, dspace-angular-main-history: edcd1aec Update client-side authentication token cookie settings in production (bram-atmire)
- ui, dspace-angular-main-history: 5d643f9c Add OIDC generic and email veriried error messages (Kim Shepherd)
- ui, dspace-angular-main-history: 338f5d00 Sanitize geospatial tooltip content (Alexandre Vryghem)
- ui, dspace-angular-main-history: 4edc0c0f Minor cleanup of Process Detail page. Load the process output log without a token in the URL (Juraj Roka)
Fixed rules found nothing. They miss most things.
````

## Answer 1

1. **Proxy setting:** `X-Forwarded-*` headers from any sender were applied; now only those from loopback, the UI address and IPv4 addresses in `proxies.trusted.ipranges` are, so list your proxy there and remove any `FRAMEWORK` override of `server.forward-headers-strategy` ([proxy headers](Changes/backend/57e752072bd8)).
2. **Logins:** OIDC now refuses an email the provider has not marked verified (override: `authentication-oidc.login.disable-email-verified = true`), and [disabled OIDC no longer answers](Changes/backend/b6b058fd163d); Shibboleth headers were read on every path, now only on `/api/authn/shibboleth`, so check your Apache setup ([OIDC check](Changes/backend/7dd62bfe92b5)).
3. **Rights:** [moving or submitting into a collection](Changes/backend/f2b22471bec2) now needs the right to add to it; an ["all files" copy request](Changes/backend/0a17b10f9b3d) opened any file and now only that item's original files; other spellings of the target option no longer get past the checks in [curate](Changes/backend/696315ef800b) and [bulk access](Changes/backend/1a00b5a55c7c); [deleting a missing QA event](Changes/backend/815d10d90893) is now refused.
4. **Scripts:** `solr-core-management` can no longer run over REST, its `-d` must be inside the allowed folders (by default `exports/solr` or `imports/solr`) and each export gets a new subfolder, so adjust cron jobs; `isVisibleFromUI` is gone, so remove it from your own script definitions or expect startup to fail ([Solr script](Changes/backend/0c9618d793d4)).
5. **Build:** Maven 3.8 was enough, now 3.9 is required; they wrote that a newer XML plugin needs it and 3.8 is end-of-life ([Maven 3.9](Changes/backend/40e4c5bf637a)).
6. **Now rejected:** search queries containing `{!`, `_query_:` or `_val_:` ([Solr check](Changes/backend/1937b97687fc)), and ORE harvesting of files from hosts that resolve to loopback or link-local addresses ([ORE check](Changes/backend/3de7ed11e450)).
7. Otherwise there is [escaping in the HAL Browser](Changes/backend/9d74a6f22973) and [map tooltips](Changes/ui/338f5d00bb22), a [safer login cookie](Changes/ui/edcd1aec7630), [no token in the process log URL](Changes/ui/4edc0c0fb612), [read-only mode for some GET requests](Changes/backend/74c0e88c8183), and translations, small UI fixes and tool updates; I did not read translations or most test files, and read the moved Solr script code only in part.

## Answer 2

1. Proxy headers: `X-Forwarded-*` was accepted from any client, and now only from loopback, the UI address and `proxies.trusted.ipranges` (IPv4 only), so list any other proxy there and drop a local `forward-headers-strategy=FRAMEWORK` override. [Proxy headers](Changes/backend/57e75207)
2. Logins: OIDC now refuses an email not marked verified (`disable-email-verified` turns the check off), and Shibboleth headers are read only on `/api/authn/shibboleth` instead of any path, so check that your Apache setup protects that path with `mod_shib`. [OIDC](Changes/backend/7dd62bfe), [Shibboleth](Changes/backend/b6b058fd)
3. `solr-core-management` could use any directory and now only the allowed export/import folders (by default under `exports/solr` and `imports/solr`), with each export in a new subfolder and no running over REST, so adjust your scripts. [Solr export/import](Changes/backend/0c9618d7)
4. Permissions: before, any logged-in user could change access rules through `bulk-access-control`, and an object's admin could curate other objects; now both check admin rights on the target. [Bulk access](Changes/backend/1a00b5a5), [Curate](Changes/backend/696315ef)
5. Moving or depositing an unsubmitted item now requires submit rights on the collection, and an "all files" request-a-copy link now opens only the requested item's main files (before, other files too). [Collection rights](Changes/backend/f2b22471), [Request a copy](Changes/backend/0a17b10f)
6. Building now needs Maven 3.9 instead of 3.8, and searches containing `{!...}`, `_query_` or `_val_` are now rejected. [Maven](Changes/backend/40e4c5bf), [Search](Changes/backend/1937b976)
7. The rest I read includes hardening in the [HAL Browser](Changes/backend/9d74a6f2), [harvesting](Changes/backend/3de7ed11), [map tooltips](Changes/ui/338f5d00), [login cookie](Changes/ui/edcd1aec) and [process log link](Changes/ui/4edc0c0f), plus [faster read requests](Changes/backend/74c0e88c), translations and dependency updates. The [10.2](Changes/backend/e07758d1), 9.5 and 8.6 tag merges change no files.

## Answer 3

1. **Reverse proxy:** `X-Forwarded-*` headers used to be applied from any client, and now only from trusted proxies with `useProxies` on, so a proxy that is not on loopback or the UI address must be listed in `proxies.trusted.ipranges`, and your own `server.forward-headers-strategy=FRAMEWORK` override would switch the new check off ([Trust forwarded headers only from proxies](Changes/backend/57e752072bd8)).
2. **Login:** OIDC used to accept any email from the provider and now requires `email_verified` (if your provider lacks it, there is `authentication-oidc.login.disable-email-verified`) ([Check OIDC email](Changes/backend/7dd62bfe92b5)), and Shibboleth HTTP headers are now read only on `/api/authn/shibboleth`, while other paths need request attributes such as AJP ([Limit Shibboleth and OIDC endpoints](Changes/backend/b6b058fd163d)).
3. **By hand:** builds now need Maven 3.9 instead of 3.8 ([Require Maven 3.9](Changes/backend/40e4c5bf637a)), and `solr-core-management -d` took any directory but now only one under `exports/solr` (export) or `imports/solr` (import) by default, and your own `scripts.xml` must drop the removed `isVisibleFromUI` property or it should fail to load ([Restrict Solr export and import](Changes/backend/0c9618d793d4)).
4. **Who may do what:** an "all files" request-a-copy link reached any file and now only that item's original files ([Request a copy](Changes/backend/0a17b10f9b3d)), submitting or moving into a collection now checks the right to add there ([Collection check](Changes/backend/f2b22471bec2)), and other ways of writing the target option no longer get past the permission check in [bulk access control](Changes/backend/1a00b5a55c7c) and [curate](Changes/backend/696315ef800b).
5. **Now refused:** search queries with `{!...}`, `_query_:` or `_val_:` used to reach Solr ([Validate Solr queries](Changes/backend/1937b97687fc)), and ORE harvesting now blocks loopback and link-local addresses, including names that resolve to them ([Check ORE hosts](Changes/backend/3de7ed11e450)).
6. Otherwise there are security fixes ([login cookie](Changes/ui/edcd1aec), [map tooltips](Changes/ui/338f5d00), [log link without token](Changes/ui/4edc0c0f), [HAL Browser](Changes/backend/9d74a6f22973), [QA events](Changes/backend/815d10d90893)), [faster read-only GET requests](Changes/backend/74c0e88c8183), and translations, dependency updates, tests and small cleanups; translation-only and lock-file-only changes and most test code were not read.
