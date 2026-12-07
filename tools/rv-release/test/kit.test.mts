// Host reason (ARC-03): static checks of the release kit's bash and node steps (tools/rv-release/steps), which cannot run without
// credentials and outward effects. They keep the kit consistent with parts.json: every step exists, parses, and only waits for steps
// that its own part, a part it needs, or the shared binding runs first (DEL-83: a part never depends on a part it is independent of).
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import type { Part, Step } from "../lib/parts.mts";
import { loadParts, STAGES } from "../lib/parts.mts";

const ROOT = new URL("..", import.meta.url).pathname;
const STEPS = join(ROOT, "steps");
const model = loadParts();

function walk(dir: string): string[] {
	return readdirSync(dir).flatMap((name) => {
		const path = join(dir, name);
		return statSync(path).isDirectory() ? walk(path) : [path];
	});
}
const files = walk(STEPS);
const isBash = (path: string) => path.endsWith(".sh") || /\/(run|record-word|retain-full)$/.test(path);

test("every bash file in the kit parses", () => {
	const bash = files.filter(isBash);
	assert.ok(bash.length > 40, "the kit's bash files are present");
	for (const file of bash) execFileSync("bash", ["-n", file], { stdio: "pipe" });
});

test("every node file in the kit parses", () => {
	for (const file of files.filter((f) => /\.[mc][jt]s$/.test(f))) execFileSync(process.execPath, ["--check", file], { stdio: "pipe" });
});

/** The ordered steps of one part: `{ step, args }` over its stages, in the order the command runs them. */
const ordered = (part: Part) => STAGES.flatMap((stage) => (part[stage] ?? []).filter((s): s is Step => Boolean(s.step)).map((s) => ({ ...s, stage })));

test("every step of parts.json is a script in the kit, and the rollback steps too", () => {
	for (const part of model.parts) {
		for (const item of [...ordered(part), ...(part.rollback?.steps ?? [])]) {
			assert.ok(files.includes(join(STEPS, `${item.step}.sh`)), `${part.id}: steps/${item.step}.sh is missing`);
		}
	}
});

test("a step waits only for steps its own part, a part it needs, or the shared binding runs first", () => {
	const owners = new Map<string, {part: string; index: number}[]>();
	for (const part of model.parts) ordered(part).forEach((item, index) => owners.set(item.step, [...(owners.get(item.step) ?? []), { part: part.id, index }]));
	const needed = (id: string, seen = new Set<string>()) => {
		for (const need of model.byId.get(id)!.needs) if (!seen.has(need)) { seen.add(need); needed(need, seen); }
		return seen;
	};
	let checked = 0;
	// One step can serve two parts with different arguments (11-windows: "site" for the walk, "bonus" for the public build), so a step's
	// prerequisites may come from any part that runs it; a step that only one part runs is held to that part.
	const steps = new Map<string, Part[]>();
	for (const part of model.parts) for (const item of ordered(part)) steps.set(item.step, [...(steps.get(item.step) ?? []), part]);
	for (const [step, parts] of steps) {
		const allowed = new Set(["shared"]);
		for (const part of parts) for (const id of [part.id, ...needed(part.id), ...(part.closingAfter ?? [])]) allowed.add(id);
		const text = readFileSync(join(STEPS, `${step}.sh`), "utf8").split("\n").filter((line) => !line.trimStart().startsWith("#")).join("\n");
		for (const [, after] of text.matchAll(/(?:^|[;{(]|\bthen|\bdo)\s*after ([0-9a-z]+(?:-[0-9a-z]+)*)/gm)) {
			checked += 1;
			assert.ok(files.includes(join(STEPS, `${after}.sh`)), `${step}: after ${after} names no step`);
			const where = owners.get(after);
			if (!where) continue; // an internal sub-step of a part's own step (the mail window runs 51 to 59)
			assert.ok(where.some((w) => allowed.has(w.part)), `${step} waits for ${after}, which belongs to ${where.map((w) => w.part).join("/")}: not its part, a part it needs, or shared`);
			for (const part of parts.filter((p) => where.some((w) => w.part === p.id) && !p.closingAfter?.includes(p.id))) {
				const here = ordered(part).findIndex((x) => x.step === step);
				if (!where.some((w) => w.part !== part.id)) assert.ok(where.some((w) => w.part === part.id && w.index < here), `${part.id}/${step} waits for ${after}, which runs later in the same part`);
			}
		}
	}
	assert.ok(checked > 20, `the lint saw the kit's after-checks (${checked})`);
});

test("a step before the deploys never needs a deploy to have happened", () => {
	// Every prepare and checks step of every part runs before any part deploys (DEL-83), so none may require the prod merge, which only the
	// prod part's deploy makes true: private prod at FINAL (check_prod, ref prod = FINAL) or the prod-merge receipt. 49b-preflight checks them.
	const needsMerge = /check_prod|ref prod\)" = "\$FINAL"|prod-merge\.json|\bafter (14-private-prod|41-deploy|42-verify)\b/;
	let seen = 0;
	for (const part of model.parts) {
		for (const stage of ["prepare", "checks"] as const) {
			for (const item of (part[stage] ?? []).filter((s): s is Step => Boolean(s.step))) {
				seen += 1;
				const text = readFileSync(join(STEPS, `${item.step}.sh`), "utf8").split("\n").filter((line) => !line.trimStart().startsWith("#")).join("\n");
				assert.doesNotMatch(text, needsMerge, `${part.id}/${stage}/${item.step} needs the prod merge, but runs before every deploy`);
			}
		}
	}
	assert.ok(seen >= 10, "the lint saw the prepare and checks steps");
});

test("no step is shared by a part that could run without the part it needs", () => {
	// The independence rule (DEL-83): richview.ai and app.richview.ai share the prod merge and nothing else.
	const site = model.byId.get("site")!, hosted = model.byId.get("hosted")!;
	assert.ok(!site.needs.includes("hosted") && !hosted.needs.includes("site"), "site and hosted do not need each other");
	assert.ok(!site.closingAfter && hosted.closingAfter?.every((id) => id === "public"), "only the sign-up reopening waits, and only for the public part when it is chosen");
});

test("the kit holds no pins of one release", () => {
	// The release's own values live in its descriptor (release.json). Named long-lived approvals remain: the provider section
	// approved with release 29 (check-privacy.mjs, provider-check.sh) and the Windows tools of release 27 (a default of lib.sh).
	const forbidden = /2c220f59|3d62257a|091eac49|candidate\/3\d|release-3\d|\bv3\.[01]\.\d|vol-0[0-9a-f]{6}|snap-0[0-9a-f]{6}|ffbd972b|e742a801|14bcb9b1|46d7631b|867765c1/;
	for (const file of files) {
		const hit = readFileSync(file, "utf8").split("\n").findIndex((line) => forbidden.test(line));
		assert.equal(hit, -1, `${file.slice(ROOT.length)} line ${hit + 1} pins a release`);
	}
});

test("the hosted steps read what hosted replaces, no other step does, and every step reads the rest from bases.sh", () => {
	// app.richview.ai can replace an earlier candidate than the rest of the release (the descriptor's hosted section; steps/bases.sh), so a hosted step that
	// compared the host with the release's old commit would refuse a correct release, and a website step that read the host's would deploy against the wrong one.
	const code = (file: string) => readFileSync(file, "utf8").split("\n").filter((line) => !line.trimStart().startsWith("#")).join("\n");
	const hosted = ["49-archive", "49b-preflight", "51-hosted-before", "53-outbox", "55-update", "hosted-plan", "recover-roll", "recover-roll-plan"];
	const release = /\$\{?(OLD|OLD_CANDIDATE|OLD_JOURNAL|OLD_RETAINED|BASE|PREV)\b/;
	for (const step of hosted) {
		const text = code(join(STEPS, `${step}.sh`));
		assert.match(text, /\$\{?HOSTED_OLD/, `${step} reads what hosted replaces`);
		assert.doesNotMatch(text, release, `${step} reads the release's old commit, not hosted's`);
	}
	const users = files.filter((f) => f.endsWith(".sh") && /\$\{?HOSTED_(OLD|PREV|UPDATE)/.test(code(f))).map((f) => f.slice(STEPS.length + 1, -3)).sort();
	assert.deepEqual(users, [...hosted, "bases", "check-inputs"].sort(), "only hosted's steps, the preflight and bases.sh itself read hosted's own base");
	assert.match(code(join(STEPS, "lib.sh")), /^source "\$S\/bases\.sh"$/m, "lib.sh reads every base from bases.sh");
	assert.doesNotMatch(code(join(STEPS, "lib.sh")), /^OLD=|^PREV=|^OLD_JOURNAL=/m, "and defines none itself");
	assert.match(code(join(STEPS, "15-seed.sh")), /\$SCANS\/scan-/, "the seed's scans come from the release that published the public repository");
	assert.doesNotMatch(code(join(STEPS, "15-seed.sh")), /\$PREV\/scan-/);
	assert.match(code(join(STEPS, "40-dry-run.sh")), /save BASELINE_KEPT_SHA/, "a kept baseline's evidence reaches the journal the site's go binds");
});

test("the kit accepts a change of the Worker's or the Windows walk's source only through a recorded review", () => {
	// Release 32's candidate changed these paths in a refactor that changed no behaviour; a bare `git diff --exit-code` refused it, and loosening the check would let
	// any change pass. Every place that compared them goes through unchanged_or_reviewed (lib/review.mts).
	const code = (file: string) => readFileSync(file, "utf8").split("\n").filter((line) => !line.trimStart().startsWith("#")).join("\n");
	const bare = /git diff --(?:exit-code|quiet)[^\n]*(?:cloudflare\/|wrangler\.toml|windows-e2e\/walk\.sh)/;
	for (const step of ["check-inputs", "40-dry-run", "41-deploy", "11-windows"]) {
		const text = code(join(STEPS, `${step}.sh`));
		assert.match(text, /unchanged_or_reviewed (?:site-worker|windows-walk) "\$(?:OLD|BASE)"/, `${step} asks for a recorded review`);
		assert.doesNotMatch(text.replace(/if ! git diff --quiet "\$BASE" "\$FINAL" -- cloudflare\/ wrangler\.toml/g, ""), bare, `${step} still compares the paths bare`);
	}
	assert.match(code(join(STEPS, "40-dry-run.sh")), /save REVIEW_SITE_WORKER/, "the review's digest reaches the journal the site's go binds");
	assert.match(code(join(STEPS, "40-dry-run.sh")), /grep -Fq "\$\(get REVIEW_SITE_WORKER\)" "\$\(get PACKET\)"/, "a reviewed behaviour change is bound only when the packet names that record");
	assert.match(code(join(STEPS, "41-deploy.sh")), /hashfile "\$L\/reviews\/site-worker\.json"\)" = "\$\(get REVIEW_SITE_WORKER\)"/, "the deploy refuses a record other than the one the go is bound to");
	assert.match(code(join(STEPS, "site-authority.sh")), /review-check --release "\$D" --key site-worker --old "\$BASE" --paths cloudflare\/,wrangler\.toml --section/, "the website packet shows a reviewed Worker change");
	assert.match(code(join(STEPS, "check-inputs.sh")), /\$LENOVO_DOCKER_RELEASE\/lenovo-bin\/docker/, "Lenovo's wrapper is read from the release that last built there");
	assert.doesNotMatch(code(join(STEPS, "check-inputs.sh")), /\$\(dget \.previous\.release\)\/lenovo-bin/);
});

test("retain-full keeps the manifest in the release's own folder, from the descriptor, and never in the kit", { skip: ["jq", "shasum"].some((tool) => spawnSync("which", [tool]).status !== 0) && "needs jq and shasum" }, () => {
	// The step moved into git with the kit: the folder it used to find beside itself is now tools/rv-release, which holds no release's evidence.
	const home = mkdtempSync(join(tmpdir(), "rvretain-")), id = "full-20261126T234532Z-aaaaaaaaaa", sha = `aaaaaaaaaa${"b".repeat(30)}`;
	const evidence = join(home, ".local/share/richview-gate/evidence"), kept = join(home, "tmp/richview-rewrite/bin-release/aaaaaaaaaa"), release = join(home, "launch/release-x");
	for (const dir of [join(evidence, "receipts"), join(evidence, "runs", id), kept, release]) mkdirSync(dir, { recursive: true });
	const manifest = `${JSON.stringify({ schema: 1, mode: "full", inputs: { commit: sha, dirty: false } })}\n`;
	writeFileSync(join(evidence, "receipts", `${id}.json`), JSON.stringify({ kind: "full", id, result: "pass", commit: sha }));
	for (const file of [join(evidence, "runs", id, "build-manifest.json"), join(kept, "build-manifest.json")]) writeFileSync(file, manifest);
	const retain = (env: Record<string, string>) => spawnSync("bash", [join(STEPS, "retain-full"), id], { encoding: "utf8", env: { ...process.env, HOME: home, ...env } });
	assert.equal(retain({}).status, 2, "with no release named it refuses instead of guessing a folder");
	const done = retain({ RV_RELEASE_DESCRIPTOR: join(release, "release.json") });
	assert.equal(done.status, 0, done.stderr);
	assert.equal(readFileSync(join(release, "retained-full", id, "build-manifest.json"), "utf8"), manifest);
	assert.match(done.stdout, new RegExp(`Retained ${id} at ${sha}`));
	assert.ok(!existsSync(join(ROOT, "retained-full")), "nothing is written into the kit");
});

test("no kit script writes the CLI version a release expects: the descriptor's binaryVersion is passed in", () => {
	// Release 32 is 3.1.0; three scripts that check the installed CLI's `--version` line still expected `richview 3.0.0`, which would have failed 17-linux and 18-stage
	// on the first run. The line a release expects is built from the descriptor (lib.sh's BINVER), and the scripts that run on Lenovo, from a copy, get it as an argument.
	for (const file of files) {
		const hit = readFileSync(file, "utf8").split("\n").findIndex((line) => /\brichview \d+\.\d+\.\d+\b/.test(line));
		assert.equal(hit, -1, `${file.slice(ROOT.length)} line ${hit + 1} writes a CLI version`);
	}
	const code = (file: string) => readFileSync(join(STEPS, file), "utf8").split("\n").filter((line) => !line.trimStart().startsWith("#")).join("\n");
	assert.match(code("17-linux.sh"), /lenovo-build\.sh' '\$FINAL' '\$kind' '\$BINVER'/, "17-linux gives both Lenovo builds the version");
	const stage = code("kit/stage-check.sh");
	assert.match(stage, /version=\$\(jq -er \.binaryVersion "\$D"\)/, "18-stage reads it from the descriptor");
	assert.match(stage, /verify-staged\.sh" "\$seed" "\$kit" "\$r\/mac-server-\$short\.log" "\$version"/, "and gives it to the macOS verification");
	assert.match(stage, /verify-staged\.sh" "\$rr\/next-\$short" "\$kit" "\$rr\/linux-server-\$short\.log" "\$version"/, "and to the Linux one on Lenovo");
	assert.match(stage, /'\$version'" > "\$r\/verify-linux-/, "which the ssh call passes on");
});

test("the scripts that run on Lenovo refuse to start without a valid version, and write nothing", () => {
	const run = (script: string, args: string[]) => spawnSync("bash", [join(STEPS, "kit", script), ...args], { encoding: "utf8" });
	const sha = "0".repeat(40);
	for (const args of [[sha, "public"], [sha, "public", "3.1"], [sha, "private", "v3.1.0"], [sha, "public", "3.1.0 "], [sha, "public", ""]]) {
		const result = run("lenovo-build.sh", args);
		assert.equal(result.status, 2, `lenovo-build.sh ${JSON.stringify(args.slice(1))}: ${result.stderr}`);
		assert.match(result.stderr, /usage: lenovo-build\.sh FINAL public\|private BINARY_VERSION/);
	}
	assert.deepEqual(readdirSync(join(STEPS, "kit")).filter((name) => name.endsWith(".status")), [], "an early refusal leaves no status file");
	for (const args of [["s", "k", "log"], ["s", "k", "log", "3.1"], ["s", "k", "log", "3.1.0-rc1"]]) {
		const result = run("verify-staged.sh", args);
		assert.equal(result.status, 2, `verify-staged.sh ${JSON.stringify(args.slice(3))}: ${result.stderr}`);
	}
});

test("the assets of a release are listed once, in assets.sh, and every count comes from it", () => {
	const listed = execFileSync("bash", ["-c", `source "${join(STEPS, "assets.sh")}"; printf '%s\\n' "$ASSET_COUNT" "\${RELEASE_ASSETS[@]}"`], { encoding: "utf8" }).trim().split("\n");
	const [count, ...assets] = listed;
	assert.equal(Number(count), assets.length);
	assert.equal(assets.length, 14, "two installers, and an archive and an extension for each of three platforms, each with a checksum file");
	assert.deepEqual(assets.filter((name) => !name.endsWith(".sha256")).filter((name) => !/\.(tar\.gz|vsix)$/.test(name)), ["install.sh", "install.ps1"]);
	for (const name of assets.filter((n) => /\.(tar\.gz|vsix)$/.test(n))) assert.ok(assets.includes(`${name}.sha256`), `${name} has a checksum file`);
	assert.equal(assets.filter((name) => name.endsWith(".vsix")).length, 3);
	const code = (file: string) => readFileSync(file, "utf8").split("\n").filter((line) => !line.trimStart().startsWith("#")).join("\n");
	// No other step lists the assets again or counts them: a platform loop, an asset array of installers, or a number of assets.
	const relisted = /ASSETS=\(install\.sh|in aarch64-apple-darwin|-eq 8\b|= 8; for|tail -8\b|\.assets\|length\)==\d|\.assets\|length\)==\$\{?8\}?/;
	for (const file of files.filter((f) => isBash(f) && !f.endsWith("/assets.sh"))) assert.doesNotMatch(code(file), relisted, `${file.slice(ROOT.length)} lists or counts the assets itself`);
	// A count written into a single-quoted prompt would be printed as the name of the variable.
	for (const file of files.filter((f) => isBash(f))) assert.doesNotMatch(code(file), /'[^'"\n]*\$ASSET_COUNT[^'"\n]*'/, `${file.slice(ROOT.length)} prints $ASSET_COUNT literally`);
	for (const step of ["19-kit.sh", "30-release.sh", "31-downloads.sh", "kit/stage-check.sh"]) assert.match(code(join(STEPS, step)), /RELEASE_ASSETS|ASSET_COUNT/, `${step} reads the one list`);
	assert.match(code(join(STEPS, "lib.sh")), /source "\$S\/assets\.sh"/, "every step gets the list through lib.sh");
	assert.match(code(join(STEPS, "kit/stage-check.sh")), /source "\$steps\/assets\.sh"/, "and stage-check, which does not source lib.sh, sources it itself");
});

test("the checks of the previous release count the assets that release published, from the descriptor", () => {
	const code = (file: string) => readFileSync(join(STEPS, file), "utf8").split("\n").filter((line) => !line.trimStart().startsWith("#")).join("\n");
	for (const step of ["check-inputs.sh", "reopen-signup-after-privacy.sh"]) assert.match(code(step), /prev_assets/, `${step} reads the previous release's count`);
	assert.match(code("lib.sh"), /previousAssetCount/);
	// A descriptor without the number is refused with a message, not with an unexplained jq failure.
	const run = (descriptor: string) => spawnSync("bash", ["-c", `D=${JSON.stringify(descriptor)}; die() { printf '%s\\n' "$*" >&2; exit 1; }; ${code("lib.sh").split("\n").find((line) => line.startsWith("prev_assets()"))}; prev_assets`], { encoding: "utf8" });
	const dir = mkdtempSync(join(tmpdir(), "rv-prev-"));
	for (const [json, expected] of [['{"previousAssetCount":8}', 8], ['{"previousAssetCount":14}', 14]] as const) {
		const path = join(dir, "d.json");
		writeFileSync(path, json);
		const result = run(path);
		assert.equal(result.status, 0, result.stderr);
		assert.equal(Number(result.stdout), expected);
	}
	for (const json of ["{}", '{"previousAssetCount":0}', '{"previousAssetCount":8.5}', '{"previousAssetCount":"8"}']) {
		const path = join(dir, "d.json");
		writeFileSync(path, json);
		const result = run(path);
		assert.equal(result.status, 1, json);
		assert.match(result.stderr, /must name previousAssetCount/, json);
	}
});

test("package-vsix.sh packages one target from a staged checkout and a folder of programs, and from nothing else", { skip: ["rsync"].some((tool) => spawnSync("which", [tool]).status !== 0) && "needs rsync" }, () => {
	const script = join(STEPS, "kit/package-vsix.sh");
	const dir = mkdtempSync(join(tmpdir(), "rv-package-"));
	const put = (path: string, text: string, mode = 0o644) => { mkdirSync(join(path, ".."), { recursive: true }); writeFileSync(path, text, { mode }); };
	const checkout = join(dir, "checkout"), extension = join(checkout, "packages/vscode");
	for (const file of ["dist/extension.js", "dist/THIRD-PARTY-NOTICES.txt", "dist/THIRD-PARTY-NOTICES-ALL.txt", "web/richview_runtime.js", "web/richview_runtime_bg.wasm", "web/richview_runtime_bg.wasm.gz", "font-licenses/Face.txt", "package.json"]) put(join(extension, file), file);
	// What the checkout's own build left beside the staged files, none of which may reach another platform's package.
	put(join(extension, "bin/richview-editor"), "this platform's editor"); put(join(extension, "bin/richview-sql-worker"), "this platform's worker");
	put(join(extension, "node_modules/left/over.js"), "x"); put(join(extension, "richview-vscode-linux-x64-3.1.0.vsix"), "an earlier package");
	// A vsce that writes the list of files it was given into the package, and the arguments it was called with.
	put(join(checkout, "node_modules/.bin/vsce"), '#!/bin/bash\nout=; while [ $# -gt 0 ]; do case "$1" in --out) out=$2; shift;; *) args="$args $1";; esac; shift; done\n{ echo "args:$args"; find . -type f | sort; } > "$out"\n', 0o755);
	const programs = join(dir, "windows-native");
	put(join(programs, "richview-editor.exe"), "windows editor"); put(join(programs, "richview-sql-worker.exe"), "windows worker"); put(join(programs, "richview.exe"), "the CLI");
	const out = join(dir, "out/richview-vscode-win32-x64.vsix");
	const run = (...args: string[]) => spawnSync("bash", [script, ...args], { encoding: "utf8" });
	const done = run(checkout, "win32-x64", programs, out);
	assert.equal(done.status, 0, done.stderr);
	const listing = readFileSync(out, "utf8").split("\n");
	assert.match(listing[0], /^args: package --no-dependencies --target win32-x64$/);
	assert.deepEqual(listing.slice(1).filter(Boolean).filter((line) => line.startsWith("./bin/")), ["./bin/richview-editor.exe", "./bin/richview-sql-worker.exe"], "only the given platform's two programs, not the checkout's and not the CLI");
	assert.ok(listing.includes("./dist/extension.js") && listing.includes("./web/richview_runtime_bg.wasm") && listing.includes("./font-licenses/Face.txt"));
	assert.ok(!listing.some((line) => /node_modules|\.vsix/.test(line)), "nothing the build left beside the staged files");
	assert.match(run(checkout, "win32-x64", programs, out).stderr, /refusing to overwrite/, "an existing package is never replaced");
	assert.equal(run(checkout, "freebsd-x64", programs, join(dir, "x.vsix")).status, 2);
	assert.equal(run(checkout, "linux-x64", programs, join(dir, "x.zip")).status, 2);
	assert.match(run(checkout, "linux-x64", programs, join(dir, "x.vsix")).stderr, /missing native program .*richview-editor\b/, "the Linux package wants the Linux programs, not the .exe ones");
	assert.equal(run(checkout).status, 2);
});
