import { execFile } from "node:child_process";
import { once } from "node:events";
import { access, readFile, readdir } from "node:fs/promises";
import { createServer } from "node:http";
import { homedir } from "node:os";
import { extname, join, relative, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { promisify } from "node:util";
import { gzipSync } from "node:zlib";

const exec = promisify(execFile);
const type = {
  ".css": "text/css",
  ".html": "text/html",
  ".js": "text/javascript",
  ".mjs": "text/javascript",
  ".wasm": "application/wasm",
  ".woff2": "font/woff2",
};

export async function serve(directory, richview) {
  const files = new Map();
  async function add(url, file) {
    const extension = extname(file);
    if (!type[extension]) return;
    const bytes = await readFile(file);
    files.set(url, {
      body: extension === ".woff2" ? bytes : gzipSync(bytes, { level: 9 }),
      headers: {
        "cache-control": "no-store",
        "content-type": type[extension],
        ...(extension === ".woff2" ? {} : { "content-encoding": "gzip" }),
      },
    });
  }
  for (const file of await readdir(directory)) {
    if (file.endsWith(".html") || file.endsWith(".css") || file.endsWith("-page.mjs")
      || ["dataset.mjs", "browser.mjs", "pixels.mjs", "timing.mjs", "spec.mjs"].includes(file)) {
      await add(`/${file}`, join(directory, file));
    }
  }
  await add("/echarts.min.js", join(directory, "node_modules/echarts/dist/echarts.min.js"));
  const dist = join(richview, "dist");
  for (const file of await readdir(dist, { recursive: true, withFileTypes: true })) {
    if (!file.isFile()) continue;
    const path = join(file.parentPath, file.name);
    // Only the browser import graph needs to be served.
    if (!/\b(svg|react|richview_charts_svg)\.js$/.test(path) && !path.includes("_svg_bg.wasm")) {
      await add(`/richview/dist/${relative(dist, path)}`, path);
    }
  }
  const server = createServer((request, response) => {
    const found = files.get(new URL(request.url, "http://127.0.0.1").pathname);
    if (!found) {
      response.writeHead(404).end();
      return;
    }
    response.writeHead(200, {
      ...found.headers,
      "content-length": found.body.length,
    }).end(found.body);
  }).listen(0, "127.0.0.1");
  await once(server, "listening");
  return { url: `http://127.0.0.1:${server.address().port}`, close: () => server.close() };
}

export async function gpuWindow(scratch, signal) {
  if (process.platform !== "darwin") throw new Error("The granted hardware run is on Claw Mini");
  const hold = resolve(homedir(), "tmp/richview-rewrite/target/.rv-perf-quiet");
  let waiting = false;
  for (;;) {
    signal?.throwIfAborted();
    if (new Date().getHours() >= 7) throw new Error("The Claw Mini benchmark window ended at 07:00");
    const [perfQuiet, jobs, files] = await Promise.all([
      access(hold).then(() => true, error => {
        if (error.code === "ENOENT") return false;
        throw error;
      }),
      exec("launchctl", ["list"]),
      exec("du", ["-sk", scratch]),
    ]);
    if (Number.parseInt(files.stdout, 10) >= 900_000) throw new Error("Benchmark scratch reached 900 MB");
    if (/^\s*\d+\s+-?\d+\s+dev\.daniel\.richview-lead-full-/m.test(jobs.stdout)) {
      throw new Error("The RichView full ended the Claw Mini benchmark window");
    }
    if (!perfQuiet) {
      const end = new Date();
      end.setHours(7, 0, 0, 0);
      if (end <= new Date()) throw new Error("The Claw Mini benchmark window ended at 07:00");
      return end.getTime();
    }
    if (!waiting) console.log("The release measurement has the host. Waiting before the next trial.");
    waiting = true;
    await sleep(5_000, undefined, { signal });
  }
}

async function browserRss(pid) {
  const { stdout } = await exec("ps", ["-axo", "pid=,ppid=,rss="]);
  const children = new Map();
  const rss = new Map();
  for (const row of stdout.trim().split("\n")) {
    const [child, parent, resident] = row.trim().split(/\s+/).map(Number);
    rss.set(child, resident);
    if (!children.has(parent)) children.set(parent, []);
    children.get(parent).push(child);
  }
  const queue = [pid];
  let total = 0;
  for (const child of queue) {
    total += rss.get(child) ?? 0;
    queue.push(...(children.get(child) ?? []));
  }
  return total * 1024;
}

export async function memoryProbe(pid) {
  const baseline = await browserRss(pid);
  let peak = baseline;
  let running = true;
  const loop = (async () => {
    while (running) {
      await sleep(80);
      if (running) peak = Math.max(peak, await browserRss(pid));
    }
  })();
  return async () => {
    running = false;
    await loop;
    return { baseline, peak, aboveBlank: peak - baseline };
  };
}
