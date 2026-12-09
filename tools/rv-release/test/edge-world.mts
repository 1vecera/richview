// Host reason (ARC-03): a staged deploy folder and a stand-in for the Workers runtime serving it, for the tests of the checks before a deploy (DEL-83).
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { CheckContext, SiteChecker } from "../lib/predeploy.mts";
import { stagedHeaders, INSTALL_COMMAND } from "../lib/probes.mts";
import { checkLiveRoutes, verifyLiveRoutes } from "../../rv-gate/deploy-site.mjs";

export const sha = (bytes: Buffer) => createHash("sha256").update(bytes).digest("hex");
export function files(root: string, prefix = ""): string[] {
	return readdirSync(join(root, prefix)).sort().flatMap((name) => { const rel = prefix ? `${prefix}/${name}` : name; return statSync(join(root, rel)).isDirectory() ? files(root, rel) : [rel]; });
}

/** A staged deploy folder: the routes map, the install switch, and a built site of a few pages. */
export function stagedSite({ serve = ["/", "/page"] } = {}) {
	const worktree = mkdtempSync(join(tmpdir(), "rvedge-")), web = join(worktree, "dist/web");
	mkdirSync(join(worktree, "assets/install"), { recursive: true });
	mkdirSync(web, { recursive: true });
	writeFileSync(join(worktree, "assets/routes.json"), JSON.stringify({ serve, install: ["/install"], redirect: { "/old": "/page" }, gone: ["/gone"] }));
	writeFileSync(join(worktree, "assets/install/release.json"), JSON.stringify({ enabled: true }));
	writeFileSync(join(web, "index.html"), "<h1>home</h1>");
	writeFileSync(join(web, "page.html"), "<h1>page</h1>");
	writeFileSync(join(web, "doc.html"), "<h1>doc</h1>");
	writeFileSync(join(web, "install.html"), `<pre>${INSTALL_COMMAND}</pre>`);
	writeFileSync(join(web, "richview_runtime.js"), "// runtime");
	writeFileSync(join(web, "richview_runtime_bg.wasm"), "wasm");
	writeFileSync(join(web, "_headers"), "/*\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: no-referrer\n/\n  Content-Security-Policy: default-src 'self'\n");
	return { worktree, web };
}

/** A stand-in for the Workers runtime serving that folder: `.html` names redirect to the page without it, as Cloudflare answers them. */
export async function fakeEdge(web: string) {
	const server = createServer((req, res) => {
		const path = new URL(req.url!, "http://x").pathname, base = `http://${req.headers.host}`;
		const send = (status: number, body: string | Buffer = "", headers = {}) => { res.writeHead(status, headers); res.end(body); };
		if (path === "/api/interest") return send(405, "", { allow: "POST" });
		if (path === "/old") return send(301, "", { location: `${base}/page` });
		if (path.endsWith(".html")) return send(307, "", { location: `${base}${path.slice(0, -5).replace(/index$/, "") || "/"}` });
		const file = path === "/" ? "index.html" : existsSync(join(web, path.slice(1))) && statSync(join(web, path.slice(1))).isFile() ? path.slice(1) : existsSync(join(web, `${path.slice(1)}.html`)) ? `${path.slice(1)}.html` : null;
		if (!file || ["/gone", "/install.sh", "/install-release.json", "/downloads/"].includes(path)) return send(404, "not found");
		send(200, readFileSync(join(web, file)), stagedHeaders(web, path));
	});
	await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
	return { base: `http://127.0.0.1:${(server.address() as AddressInfo).port}`, stop: () => new Promise<void>((resolve) => server.close(() => resolve())) };
}

export function siteDeps(worktree: string, web: string, edges: Awaited<ReturnType<typeof fakeEdge>>[]): NonNullable<CheckContext["deps"]> {
	const filesOf = () => Object.fromEntries(files(web).map((file) => [file, { sha256: sha(readFileSync(join(web, file))), bytes: statSync(join(web, file)).size }]));
	return {
		worktree, kept: join(worktree, "kept"), wrangler: "unused", evidence: false,
		git: (_, ...args) => (args[0] === "rev-parse" ? "2c220f5929aca0cc0b59cdae0a11d5b77b9a2db2" : ""),
		site: { verifySiteBuild: () => ({ files: filesOf() }), checkLiveRoutes: checkLiveRoutes as SiteChecker["checkLiveRoutes"], verifyLiveRoutes },
		startEdge: async () => { const edge = await fakeEdge(web); edges.push(edge); return edge; },
	};
}
