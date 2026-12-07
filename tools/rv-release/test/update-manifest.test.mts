// Host reason (ARC-03): exercise the release shell step with a local Git remote and a stub GitHub release.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { releaseManifest } from "../../../cloudflare/interest-worker.ts";
import { loadParts } from "../lib/parts.mts";

test("the public step publishes immutable manifests from verified release archives", (t) => {
    const dir = mkdtempSync(join(tmpdir(), "rv-update-manifest-"));
    t.after(() => rmSync(dir, {recursive: true, force: true}));
    for (const name of ["release", "record"]) mkdirSync(join(dir, name));
    const steps = new URL("../steps/", import.meta.url);
    for (const name of ["00-check-version.sh", "34-update-manifest.sh", "assets.sh"]) copyFileSync(new URL(name,steps),join(dir,name));
    const releaseSteps = loadParts().byId.get("public")!.deploy!.map(s => s.step);
    assert.ok(releaseSteps.indexOf("34-update-manifest") > releaseSteps.indexOf("31-downloads"));
    const platforms = execFileSync("bash", ["-c", 'source "$1"; printf "%s\\n" "${RELEASE_PLATFORMS[@]}"', "_", join(dir,"assets.sh")], {encoding:"utf8"}).trim().split("\n");
    const tag = "v3.2.2";
    const assets = platforms.map((platform,i) => {
        const name = `richview-${platform}.tar.gz`, sha = String(i+1).repeat(64);
        writeFileSync(join(dir,"release",name+".sha256"),sha+"  "+name+"\n");
        return {name, state:"uploaded",size:123+i,digest:"sha256:"+sha,browser_download_url:`https://github.com/1vecera/richview/releases/download/${tag}/${name}`};
    });
    const data = {tag_name:tag, draft:false, prerelease:false, published_at:"2026-12-04T00:00:00Z",html_url:"https://github.com/1vecera/richview/releases/tag/"+tag,assets};
    const library = [
        'source "$FIXTURE/assets.sh"', 'TAG=v3.2.2', 'BINVER=${VERSION:-3.2.2}', 'NEXT=$FIXTURE', 'HERE=$FIXTURE/record', 'PUBLIC=$FIXTURE/remote.git', 'pub=(git)',
        'after() { [[ $1 != 31-downloads || ${DOWNLOADS:-ok} = ok ]]; }', 'go_text() { [[ $1 = public ]]; }',
        'gh() { cat "$FIXTURE/release.json"; }', 'die() { echo "$*" >&2; exit 1; }', 'run() { "$@"; }', 'finish() { :; }',
    ].join("\n");
    writeFileSync(join(dir,"lib.sh"),library);
    execFileSync("git",["init","--bare","-q",join(dir,"remote.git")]);
    const env = {...process.env,FIXTURE:dir,GIT_AUTHOR_NAME:"Release test",GIT_AUTHOR_EMAIL:"release@example.test",GIT_COMMITTER_NAME:"Release test",GIT_COMMITTER_EMAIL:"release@example.test"};
    const run = (step:string, overrides: Record<string,string> = {}) => spawnSync("bash",[join(dir,step+".sh")],{encoding:"utf8",env:{...env,...overrides}});
    const show = () => execFileSync("git",["--git-dir",join(dir,"remote.git"),"show","refs/heads/cli-updates:3.2.2.json"],{encoding:"utf8"});
    assert.equal(run("00-check-version").status,0);
    assert.notEqual(run("00-check-version",{VERSION:"3.2.0"}).status,0);
    const step = "34-update-manifest";
    writeFileSync(join(dir,"release.json"),JSON.stringify({...data,assets:assets.slice(1)}));
    assert.notEqual(run(step).status,0);
    writeFileSync(join(dir,"release.json"),JSON.stringify(data));
    assert.notEqual(run(step,{DOWNLOADS:"pending"}).status,0);
    const first = run(step);
    assert.equal(first.status,0,first.stderr);
    const manifest = JSON.parse(show());
    assert.equal(manifest.version,"3.2.2");
    assert.equal(manifest.released_at,data.published_at);
    assert.equal(manifest.notes_url,data.html_url);
    for (const [i,target] of platforms.entries()) assert.deepEqual(manifest.targets[target],{url:assets[i].browser_download_url,size:assets[i].size,sha256:assets[i].digest.slice(7)});
    assert.equal(run(step).status,0,"resuming the same manifest is idempotent");
    data.assets[0].size += 1;
    writeFileSync(join(dir,"release.json"),JSON.stringify(data));
    assert.notEqual(run(step).status,0,"published version cannot change");
    assert.deepEqual(JSON.parse(show()),manifest);
});

test("the website follows the GitHub latest pointer and serves only published version files", async () => {
    const calls: string[] = [];
    let latest = "3.2.2";
    const get: typeof fetch = async (url) => {
        calls.push(String(url));
        return String(url).endsWith("/latest") ? Response.redirect("https://github.com/1vecera/richview/releases/tag/v"+latest,302)
            : String(url).endsWith("/3.2.2.json") ? Response.json({version:"3.2.2"}) : new Response(null,{status:404});
    };
    const read = (file:string) => releaseManifest(new Request("https://richview.ai/releases/"+file),get);
    const response = await read("latest.json");
    assert.deepEqual(await response.json(),{version:"3.2.2"});
    assert.equal(calls[1],"https://raw.githubusercontent.com/1vecera/richview/refs/heads/cli-updates/3.2.2.json");
    latest = "3.2.1";
    assert.equal((await read("latest.json")).status,404);
    assert.equal((await read("3.2.2.json")).status,200);
    assert.equal((await read("bad.json")).status,404);
});
