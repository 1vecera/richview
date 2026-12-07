# Release command (DEL-83)

A passing full prepares its candidate as part of promotion to pre-prod. The release controller freezes the source, records the Windows walk on its full receipt, builds the archives and verifies the staged deployments. Daniel reviews the private release packet. His go then moves prod through the gate and deploys the selected parts.

## Use

The full loop starts preparation automatically after a strict promotion. An affected run, a preview and a lead-judgment promotion cannot start it. The controller prints the release packet path and records the descriptor and tools checkout in `tmp/team/launch/d16/launch/current-release.json`. The AWS allowance is USD 3 total per candidate for the Windows builds and walks, including the final published-installer check. The cost guard checks the ledger and the projected cumulative spend before each allocation.

On Claw Mini, open the prepared checkout and packet for this candidate. The packet names the source, predecessor, full, Windows evidence, dry run, staged captures, public delta, notes, hosted effects and rollback inputs.

```sh
source ~/tmp/richview-rewrite/env.sh
repo=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")
cd "$(jq -er .tools "$repo/tmp/team/launch/d16/launch/current-release.json")"
node tools/rv-release/release.mjs plan
```

After Daniel's go, from that checkout:

```sh
node tools/rv-release/release.mjs run --go "<Daniel's words>"
```

Use `report` in the same checkout for the outcome. A run with a missing packet, changed evidence or a superseded source stops before deploying. To retry an interrupted preparation, resolve the specific failure recorded in the journal and use `prepare --receipt <full receipt ID>` from its tools checkout. An active runner, unreconciled attempt marker or failure latch preserves the evidence for recovery. The site compares live captures with the reviewed staged captures. The Windows install from the published release URL runs after publication and uses the same ceiling.

The host reads the managed Windows credential item name and approved reset-test address from its private `~/tmp/richview-rewrite/release-operator.json`. The descriptor adopts the last fully deployed release as its baseline. If a previous release left parts on different versions, reconcile the per-part evidence before preparing the next release.

Historical descriptors retain their original go and replay path:

```sh
node tools/rv-release/release.mjs plan --release <release.json>
node tools/rv-release/release.mjs run --release <release.json> --stub --replay <steps.tsv> --scratch <folder>
```

The release's own values (candidate, receipt, previous candidate, tag, Windows ceiling, notes, asset list, the previous release's evidence, the build host's home folder, pins) live in the release folder's `release.json` (schema 1, see `test/fixtures/release-31.json` and `lib/descriptor.mts`). The kit reads it with `jq`, the command with `loadDescriptor`; neither has a release's value written into it. What a release publishes is the one list in `steps/assets.sh` (installers, an archive and a VS Code extension for each platform, a checksum file for each of those); the staging, check, release and download steps read it and count from it. The descriptor names the file the staging step writes that list to (`assets`) and how many assets the release being replaced published (`previousAssetCount`, which the two checks of the published release read and refuse to run without).

## When a part replaces something else, and a baseline that was kept

Two values of a release can differ from the plain case, and both live in `release.json`.

- **What a part replaces.** A release may leave a part out, so app.richview.ai can run an earlier candidate than the website. The `hosted` section then carries its own `old`, `oldCandidate` and `previous` (`release`, `journal`, optional `updateSnapshot`); without them hosted replaces what the release does. `steps/bases.sh` (sourced by `lib.sh`) turns both into `OLD`, `OLD_JOURNAL` and the like for windows, prod, site and public, and `HOSTED_OLD`, `HOSTED_OLD_CANDIDATE`, `HOSTED_OLD_JOURNAL` and `HOSTED_UPDATE_SNAPSHOT` for the hosted steps (the archive, the preflight, the before-state, the mail switch, the update and the rollback). The plan names a part that replaces something else. `publicBeforeScans` names the release folder holding the scans of the public repository as it stands (default: the previous release), because the release that published it need not be the previous one.
- **A site baseline Daniel kept.** The site's dry run authenticates the previous candidate's deployment from its journal: a passed live check. When that deploy failed one live route check and Daniel kept it, `worker.keptAfterFailedCheck` names his board answer (its `ask`, `option` and exact `label`). The baseline is then accepted only when all three hold, and the first two are checked before the dry run (check `site-baseline`): his latest answer to that ask in the board's ledger (`~/tmp/richview-rewrite/status/answers.jsonl`) is that option and label and is later than the failed check; the previous deploy's own record failed only its live route check, on the Worker the descriptor names, replacing the Worker it names, and the writer's recorded intent is that deploy's; and, in the dry run, the Worker's live deployment history shows the deployment with the writer's message, the Worker id and the deployment it replaced. What was seen is written once to `baseline-kept.json` in the journal, the journal key `BASELINE_KEPT_SHA` holds its digest, and the site's go is bound to it. A release that names no answer gets the ordinary check, and an answer alone creates no path. Nothing hand-writes an `ok-` marker.

## A change of source that changed no behaviour

The kit refuses a candidate that changed the website's Worker (`cloudflare/`, `wrangler.toml`) or the Windows walk driver (`walk.sh`, the first-boot template) from what the release replaces. A refactor such as the TypeScript migration changes those files and not what they do, and would refuse every release after it, so the check is not loosened; it accepts the change only through a **recorded review of exactly this pair of commits** (`lib/review.mts`). `node tools/rv-release/steps/review-baseline.mjs <site-worker|windows-walk> --old <commit> --final <commit> --out <release folder>`, run in a checkout with `npm ci` done, builds and compares and writes `reviews/<key>.json` with the compared files beside it:

- `site-worker`: the Worker bundle that `wrangler deploy --dry-run` builds at each commit (no credentials, nothing uploaded, the pinned wrangler), compared byte for byte once esbuild's module path comment lines are removed; `wrangler.toml` except its `main` line; the D1 migrations folder.
- `windows-walk`: the installer the stamping script emits and what it prints for the same inputs, how it refuses a bad commit, `walk.sh` once the stamping script's file name is made the same, and the first-boot template as a git blob.

Nothing is written unless every compared pair is equal; otherwise it prints which behaviour moved. The record names both commits and the digest of the paths at each, the digest of git's raw record of the change, a behaviour-neutral verdict and the digest of every stored file. `unchanged_or_reviewed` (in `lib.sh`, used by `check-inputs`, `40-dry-run`, `41-deploy` and `11-windows`) passes an unchanged path as before and a changed one only when `release.mjs review-check` finds a record that matches the two commits and both digests now: another commit, another path or a later edit matches none and is refused again. The site's go is bound to the review's digest (`REVIEW_SITE_WORKER`). `pins.dockerRelease` names the release whose Lenovo folder holds the wrapper the pin was taken from, when the previous release built nothing there.

### A change of the website's Worker made on purpose

A new route changes what the Worker does, so no bundle comes out equal and the review above refuses it. For the website's Worker only (`site-worker`; the Windows walk stays behaviour-neutral only) the kit accepts a second verdict, `behaviour-change`: a person has read the exact patch and accepts it, and Daniel's go covers it. `node tools/rv-release/steps/review-baseline.mjs site-worker --behaviour-change --reviewer "<name>" --reason "<one line>" --old <commit> --final <commit> --out <release folder>` builds and compares nothing. It stores the patch of `git diff <old> <final> -- cloudflare/ wrangler.toml` as `reviews/site-worker/change.patch`, taken with every diff option fixed and no user or system git configuration, so the same two commits give the same bytes on every machine. `reviews/site-worker.json` keeps every binding of the neutral record (both commits, the digest of the paths at each, the digest of git's raw record of the change) and adds the reviewer, the reason and the patch with its digest; `equal` is empty.

`release.mjs review-check` accepts it under the same tamper checks: another commit, other paths or a later edit refuse it, and so does a stored patch that changed or is not the patch git gives for the two commits now. The site's go is bound to the record's digest (`REVIEW_SITE_WORKER`) as before. The packet shows Daniel the change: `13-packet` puts a section "Website Worker change in this release" (who accepted it, the reason, the digest of the record and of the patch, and the patch itself) into `website-review.md` once the kit has checked the record, and `prepare` puts the same section into `release-packet.md` and lists the record and the patch among its files. `40-dry-run` binds the record only when that packet names its digest, so a record replaced after the packet was made is refused until the packet is made again.

## Release parts and inputs

| Part | Needs | Stages for a promoted release |
| --- | --- | --- |
| Windows walk (`windows`) | | prepare: select the route, cut, walk on Windows, record the walk |
| Merge private production (`prod`) | windows | prepare: the packet. deploy (go): private `origin/prod` moves to the candidate |
| richview.ai (`site`) | prod | checks: the dry run and the local-edge check. deploy (go): the Worker deploy and its verification |
| app.richview.ai (`hosted`) | prod, build | checks: the archive. deploy (go): preflight, sign-up pause, host update, mail switch. closing (go): reopen sign-up |
| Public source and release (`public`) | windows, prod, build | prepare: the Windows public build. checks: stage (which also packages the Windows extension from the Windows build's programs) and kit (which checks the three extensions). deploy (go): public push, GitHub release, downloads, installer and Windows walks |
| `build` (not selectable) | bound source, candidate for Linux | the seed, the macOS and Linux archives and the macOS and Linux VS Code extensions, run when `hosted` or `public` is chosen |

The private Windows walk overlaps the seed and macOS build. Linux follows macOS and the cut. The public Windows build uses the private walk’s settled spend and macOS inputs. The site dry run and hosted archive check run as soon as their own inputs are ready. Each deployment part is selectable (`--parts`), so a go can exclude one, as Daniel did with the public release. A chosen part's needs must be chosen too or have passed in an earlier run. `parts.json` is the one definition of this.

## One go, bound to evidence

The go is Daniel's own words and their date, free text. Before a part's outward step, the command appends a binding the part's evidence must match: the candidate, its receipt and manifest, and the part's own digests (the packet, the dry run and the Worker it replaces, the archive digests, the seed and the notes and assets hashes). The binding is written once per part and stage; if the evidence changes after it, that part is refused and the others carry on. Steps read the sentence with `release.mjs go-text`.

## Checks before a deploy

The `checks` stage of each part runs before any deploy, for every chosen part, so a failure refuses a deploy instead of finding the problem on the live site. For `site` this includes a local-edge check (`lib/predeploy.mts`): the staged deploy folder is served by `wrangler dev --local` with no Cloudflare credentials, the candidate's own route and file checks run against it, and so do the read-only header and content probes of the live comparison. Release 31's refusal of `.html` routes (c6a1d0142) is one of the routes it covers. `hosted` verifies the staged archive in its `49-archive` step.

## Independence, rollback and the report

- A part's status is passed, held, refused, failed (nothing deployed), failed and rolled back, or failed and left; a latch `FAILED.<part>` stops only that part. Skipped parts say what they waited for.
- `site` rolls back by itself when the checks after its deploy fail: DEL-05's pre-authorized rollback to the previous deployment (DEL-48). The other parts' rollbacks need Daniel's recovery words; the plan and the report name each one's command and whether its journal keys are ready. A deploy does not start unless its rollback is ready.
- Sign-up is reopened only after the hosted update is done and, when the public part is chosen, after it has finished.
- `report.md` and `report.json` in the journal list each part's outcome, checks, rollback and the go.

## What lives where

Moved into git from `tmp/` (from release 31's kit): the whole step kit (`steps/`: `run`, `lib.sh`, the numbered steps, the recovery steps, the Windows, packet, deploy and Worker-history tools, `kit/`), made descriptor-driven. The orchestrator, parts model, go binding, local edge and tests are new. Not moved: the one-off recovery scripts of the release-31 night and `11-windows-resume.sh`.

`steps/retain-full <full receipt id>` keeps the full's build manifest in the release folder named by `RV_RELEASE_DESCRIPTOR` (`retained-full/<id>/build-manifest.json`, byte-compared with the kept build); `steps/check-inputs.sh` lists what else a run reads from outside git.

Still outside git, read from `tmp/team/launch` unless an environment variable names another place: the cutover kit (`RV_CUTOVER_KIT`), the hosted provider (`RV_HOSTED_PROVIDER`), the operations scripts (`RV_RELEASE_OPS`), `release-27/windows-tools/prepare-source.sh` (`RV_PREPARE_SOURCE`), the previous release's journal and retained evidence, the release folders with their builds, and the board's answer ledger. The provider-section approval of release 29 (`check-privacy.mjs`, `provider-check.sh`) stays a named long-lived approval.

## Tests

`node --test tools/rv-release/test/*.test.mts` (the gate's `tool-tests` step runs them): parts and selection, the go binding, the stage runner (order, independence both ways, refusal before a deploy, rollback, resume), the local edge, and a lint of the kit's bash and node files against `parts.json`. The kit's outward effects are not run by the tests; the first real run is the next candidate's.
