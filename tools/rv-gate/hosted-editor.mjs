// Host reason (ARC-03): exercise the hosted editor and reader in an isolated loopback browser.
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {randomBytes} from 'node:crypto';
import {once} from 'node:events';
import {mkdtempSync, readFileSync, readdirSync, rmSync} from 'node:fs';
import {createServer} from 'node:net';
import {tmpdir} from 'node:os';
import {join, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {chromium, errors} from 'playwright';
import {launchBrowser} from './lib/browser-launch.mts';

const {values} = parseArgs({options: {bin: {type: 'string'}, 'session-only': {type: 'boolean'}}});
assert.ok(values.bin, '--bin must name the built RichView binary');
async function port() {
  const listener = createServer();
  await new Promise(done => listener.listen(0, '127.0.0.1', done));
  const value = listener.address().port;
  await new Promise(done => listener.close(done));
  return value;
}
const ports = new Set();
while (ports.size < 3) ports.add(await port());
const [pa, pr, po] = ports;
const app = `http://127.0.0.1:${pa}`, reports = `http://localhost:${pr}`;
const operator = `http://127.0.0.1:${po}`, operatorToken = randomBytes(32).toString('hex');
const store = mkdtempSync(join(tmpdir(), 'rv-hosted-editor-'));
const password = randomBytes(24).toString('hex'), email = 'author@example.test';
const pixel = 'iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEUlEQVR4nGMQERH5D8IMMAYAJtwE7SIJj3sAAAAASUVORK5CYII=';
const picture = 'https://images.unsplash.com/photo-fixture';
const failures = [];
const started = Date.now();
let fixtureKey = '';
let outsideTarget = '';
async function check(name, run) {
  try { await run(); console.log(`PASS ${name}`); }
  catch (error) { failures.push(`${name}: ${String(error?.message ?? error)}`); }
}
let child, browser, spawnError, logs = '';
try {
  child = spawn(resolve(values.bin), ['server', '--hosted', '--port', String(pa), '--report-port', String(pr), '--operator-port', String(po), '--public-url', app, '--report-origin', reports, '--data-dir', store, '--mail-outbox', join(store, 'outbox'), '--quota-bytes', '100000000'], {
    env: {PATH: process.env.PATH, HOME: store, TMPDIR: process.env.TMPDIR, RICHVIEW_OPERATOR_TOKEN: operatorToken},
    stdio: ['ignore', 'ignore', 'pipe'],
  });
  child.on('error', error => { spawnError = error; });
  child.stderr.on('data', chunk => { logs = (logs + chunk).slice(-4000); });
  let ready = false;
  for (let n = 0; n < 120; n++) {
    if (spawnError) throw spawnError;
    if (child.exitCode !== null || child.signalCode !== null) throw new Error(`Hosted fixture exited before it became ready: ${logs.replaceAll(operatorToken, '[redacted]')}`);
    const healthy = await Promise.all([app, reports].map(base => fetch(base + '/health').then(r => r.ok).catch(() => false)));
    if (healthy.every(Boolean)) { ready = true; break; }
    await new Promise(done => setTimeout(done, 250));
  }
  assert.ok(ready, 'hosted loopback listeners must become healthy');
  browser = await launchBrowser(chromium, {headless: true}, {TimeoutError: errors.TimeoutError});
  const context = await browser.newContext(), page = await context.newPage();
  await context.route('**/*', route => {
    const url = new URL(route.request().url());
    if ([app, reports].includes(url.origin)) return route.continue();
    if (url.origin === 'https://outside.test') return route.fulfill({status: 200, contentType: 'text/html', body: `<a href="${outsideTarget}">Shared report</a>`});
    if (url.origin === 'https://example.test') return route.fulfill({status: 200, contentType: 'text/html', body: 'Local external source'});
    if (url.origin === 'https://unsplash.com') return route.fulfill({status: 200, contentType: 'text/html', body: 'Local photo credit'});
    if (url.origin === 'https://images.unsplash.com') return route.fulfill({status: 200, contentType: 'image/png', body: Buffer.from(pixel, 'base64')});
    return route.abort();
  });
  await page.goto(app + '/sign-up');
  await page.getByLabel('Email').fill(email);
  await page.getByRole('button', {name: 'Send sign-up link'}).click();
  await page.getByRole('heading', {name: 'Check your mail'}).waitFor();
  const authorization = `Bearer ${operatorToken}`;
  let request;
  for (let n = 0; n < 100 && !request; n++) {
    const response = await fetch(operator + '/operator/links', {headers: {authorization}});
    assert.equal(response.status, 200);
    request = (await response.json()).manualRequests.find(item => item.to === email);
    if (!request) await new Promise(done => setTimeout(done, 100));
  }
  assert.ok(request, 'signup reached the disposable local outbox');
  const dispatch = await fetch(`${operator}/operator/mail/${request.id}/dispatch`, {method: 'POST', headers: {authorization}});
  assert.equal(dispatch.status, 200);
  const mail = await dispatch.json();
  const link = mail.body.match(/http:\/\/127\.0\.0\.1:\d+\/link\/[A-Za-z0-9_-]+/)?.[0];
  assert.ok(link, 'fixture signup link was returned by the local operator');
  await page.goto(link);
  await page.getByLabel('Name', {exact: true}).fill('Browser fixture');
  await page.getByLabel('Password', {exact: true}).fill(password);
  await page.getByLabel('Confirm password').fill(password);
  await page.getByRole('button', {name: 'Create account'}).click();
  await page.getByRole('heading', {name: 'Reports', exact: true}).waitFor();
  // Editing in the browser is an experiment each person turns on on Account: until then New
  // report gives the words for their agent instead of the editor.
  const setEditing = async on => {
    await page.goto(app + '/account');
    const editing = page.getByRole('switch', {name: /Edit in the browser/});
    if ((await editing.getAttribute('aria-checked')) !== String(on)) await Promise.all([page.waitForURL(/\/account\?m=editing/), editing.click()]);
    assert.equal(await page.getByRole('switch', {name: /Edit in the browser/}).getAttribute('aria-checked'), String(on));
  };
  await page.goto(app + '/reports/new');
  await page.getByText('Ask your agent', {exact: true}).waitFor();
  assert.equal(await page.locator('#source').count(), 0);
  await setEditing(true);
  await page.goto(app + '/reports/new');
  const org = await page.locator('body').getAttribute('data-org');
  const csrf = await page.locator('body').getAttribute('data-csrf');
  assert.ok(org && csrf);
  const publish = async (slug, source, data, files, paths) => {
    const response = await page.request.post(app + '/api/reports', {headers: {'x-richview-csrf': csrf}, data: {
      slug, org, source, new: true, reportFolder: {root: 'fixture', source: 'report.rmd', files: ['report.rmd', ...paths]}, data, files,
    }});
    assert.equal(response.status(), 200, await response.text());
  };
  const source = `---\ntitle: Links fixture\ndescription: Local fixture.\nversion: 1.0.0\nslug: links-fixture\n---\n\n# Links fixture\n\n[External source](https://example.test/source)\n\n[Evidence](evidence.csv)\n\n\`\`\`image\nsrc: ${picture}\nalt: Photo\ncredit: {author: Ada, author_url: 'https://unsplash.com/@ada'}\n\`\`\`\n`;
  const bytes = 'measure,value\na,1\n';
  await publish('links-fixture', source, {}, {'evidence.csv': Buffer.from(bytes).toString('base64')}, ['evidence.csv']);
  const key = `${org}/links-fixture`;
  fixtureKey = key;
  outsideTarget = `${reports}/r/${fixtureKey}`;
  await check('cross-site report link with valid app session', async () => {
    const hops = [];
    const record = response => {
      const url = new URL(response.url());
      if (![app, reports].includes(url.origin) || !url.pathname.startsWith('/r/')) return;
      const headers = response.request().headers();
      hops.push({listener: url.origin === app ? 'app' : 'report', status: response.status(), site: headers['sec-fetch-site'], destination: headers['sec-fetch-dest']});
    };
    page.on('response', record);
    try {
      await context.clearCookies({name: 'rv_report'});
      await page.goto('https://outside.test/');
      await page.getByRole('link', {name: 'Shared report'}).click();
      if (await page.getByRole('link', {name: 'Open report', exact: true}).count()) await page.getByRole('link', {name: 'Open report', exact: true}).click();
      await page.locator('article.rv-report').waitFor({timeout: 15000});
    } finally {
      page.off('response', record);
      console.log(`Cross-site report navigation: ${JSON.stringify(hops)}`);
    }
  });
  await check('cross-site report link without an app session', async () => {
    const visitor = await browser.newContext(), visitorPage = await visitor.newPage();
    try {
      await visitor.route('**/*', route => {
        const url = new URL(route.request().url());
        if ([app, reports].includes(url.origin)) return route.continue();
        if (url.origin === 'https://outside.test') return route.fulfill({status: 200, contentType: 'text/html', body: `<a href="${reports}/r/${key}">Shared report</a>`});
        return route.abort();
      });
      await visitorPage.goto('https://outside.test/');
      await visitorPage.getByRole('link', {name: 'Shared report'}).click();
      if (await visitorPage.getByRole('link', {name: 'Open report', exact: true}).count()) await visitorPage.getByRole('link', {name: 'Open report', exact: true}).click();
      await visitorPage.getByRole('button', {name: 'Sign in', exact: true}).waitFor({timeout: 15000});
    } finally { await visitor.close(); }
  });
  await check('hosted editor share address and app open report', async () => {
    await context.clearCookies({name: 'rv_report'});
    await page.goto(app + `/reports/${key}/edit`);
    await page.locator('#ed-share').click();
    assert.equal(new URL(page.url()).pathname, `/reports/${key}`);
    assert.equal(await page.getByRole('textbox', {name: 'Link to this report'}).inputValue(), reports + `/r/${key}`);
    await page.getByRole('link', {name: 'Open report', exact: true}).click();
    await page.locator('article.rv-report').waitFor({timeout: 15000});
    // FEA-SF-66: the host's bar stands in for the report's own and stays at the top of the window while the reader scrolls, down and back up.
    const bar = page.locator('.rv-host-bar[data-live]');
    await bar.waitFor({timeout: 15000});
    assert.equal(await page.locator('.rv-report__bar').isVisible(), false, 'one bar, never two');
    await page.evaluate(() => { const room = document.createElement('div'); room.style.height = '5000px'; document.body.append(room); });
    const tops = [];
    for (const y of [0, 700, 2500, 1200, 300, 0]) {
      await page.evaluate(top => window.scrollTo({top, behavior: 'instant'}), y);
      await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
      tops.push(await bar.evaluate(node => Math.round(node.getBoundingClientRect().top * 10) / 10));
    }
    assert.deepEqual(tops, [0, 0, 0, 0, 0, 0], `the host bar stays at the top of the window: ${tops}`);
    assert.equal(await bar.evaluate(node => getComputedStyle(node).boxShadow), 'none', 'the pinned bar casts no shadow');
  });
  await check('cross-site editor link with valid app session', async () => {
    await context.clearCookies({name: 'rv_report'});
    outsideTarget = `${app}/reports/${key}/edit`;
    try {
      await page.goto('https://outside.test/editor');
      await page.getByRole('link', {name: 'Shared report'}).click();
      if (await page.getByRole('link', {name: 'Continue', exact: true}).count()) await page.getByRole('link', {name: 'Continue', exact: true}).click();
      await page.locator('#source').waitFor({timeout: 15000});
      assert.equal(new URL(page.url()).pathname, `/reports/${key}/edit`);
    } finally {
      console.log(`Cross-site editor landing: ${new URL(page.url()).pathname}; sign-in button: ${await page.getByRole('button', {name: 'Sign in', exact: true}).count()}`);
      outsideTarget = `${reports}/r/${key}`;
    }
  });
  await check('cross-site editor link with editing off lands signed in on the report page', async () => {
    await setEditing(false);
    await context.clearCookies({name: 'rv_report'});
    outsideTarget = `${app}/reports/${key}/edit`;
    try {
      await page.goto('https://outside.test/editor');
      await page.getByRole('link', {name: 'Shared report'}).click();
      if (await page.getByRole('link', {name: 'Continue', exact: true}).count()) await page.getByRole('link', {name: 'Continue', exact: true}).click();
      // The notice that editing is off opens the folded words for the agent.
      await page.locator('details#change[open] > summary', {hasText: 'Change this report'}).waitFor({timeout: 15000});
      assert.equal(new URL(page.url()).pathname, `/reports/${key}`);
      await page.getByText('Editing in the browser is off.', {exact: false}).waitFor();
      assert.equal(await page.getByRole('button', {name: 'Sign in', exact: true}).count(), 0);
      assert.equal(await page.locator('#source').count(), 0);
    } finally {
      outsideTarget = `${reports}/r/${key}`;
      await setEditing(true);
    }
  });
  await check('editor opens with an expired report cookie', async () => {
    await context.clearCookies({name: 'rv_report'});
    await page.goto(app + `/reports/${key}/edit`);
    await page.locator('#source').waitFor({timeout: 15000});
    assert.equal(new URL(page.url()).pathname, `/reports/${key}/edit`);
  });
  await check('signed-out editor link returns to editor after sign-in', async () => {
    const visitor = await browser.newContext(), visitorPage = await visitor.newPage();
    try {
      await visitor.route('**/*', route => {
        const url = new URL(route.request().url());
        if ([app, reports].includes(url.origin)) return route.continue();
        if (url.origin === 'https://outside.test') return route.fulfill({status: 200, contentType: 'text/html', body: `<a href="${app}/reports/${key}/edit">Editor</a>`});
        return route.abort();
      });
      await visitorPage.goto('https://outside.test/editor');
      await visitorPage.getByRole('link', {name: 'Editor'}).click();
      if (await visitorPage.getByRole('link', {name: 'Continue', exact: true}).count()) await visitorPage.getByRole('link', {name: 'Continue', exact: true}).click();
      await visitorPage.getByLabel('Email').fill(email);
      await visitorPage.getByLabel('Password').fill(password);
      await visitorPage.getByRole('button', {name: 'Sign in', exact: true}).click();
      await visitorPage.locator('#source').waitFor({timeout: 15000});
      assert.equal(new URL(visitorPage.url()).pathname, `/reports/${key}/edit`);
    } finally { await visitor.close(); }
  });
  if (!values['session-only']) {
  await check('hosted preview Unsplash photo', async () => {
    await page.goto(app + `/reports/${key}/edit`);
    const img = page.frameLocator('#preview').locator('img[alt="Photo"]');
    assert.ok(await img.evaluate(async image => { await image.decode(); return image.naturalWidth; }));
  });
  await check('hosted preview external link', async () => {
    await page.goto(app + `/reports/${key}/edit`);
    await page.frameLocator('#preview').locator('html[data-rv-runtime="started"]').waitFor();
    const [opened] = await Promise.all([context.waitForEvent('page', {timeout: 10000}), page.frameLocator('#preview').getByRole('link', {name: 'External source'}).click()]);
    try {
      await opened.getByText('Local external source').waitFor();
      assert.equal(await opened.evaluate(() => window.opener === null), true);
      assert.equal(page.url(), app + `/reports/${key}/edit`);
    } finally { await opened.close(); }
  });
  await check('hosted preview photo credit link', async () => {
    await page.goto(app + `/reports/${key}/edit`);
    await page.frameLocator('#preview').locator('html[data-rv-runtime="started"]').waitFor();
    const [opened] = await Promise.all([context.waitForEvent('page', {timeout: 10000}), page.frameLocator('#preview').getByRole('link', {name: 'Ada'}).click()]);
    try {
      await opened.getByText('Local photo credit').waitFor();
      assert.equal(await opened.evaluate(() => window.opener === null), true);
      assert.equal(page.url(), app + `/reports/${key}/edit`);
    } finally { await opened.close(); }
  });
  await check('hosted preview report-file link', async () => {
    await page.goto(app + `/reports/${key}/edit`);
    await page.frameLocator('#preview').locator('html[data-rv-runtime="started"]').waitFor();
    const [download] = await Promise.all([page.waitForEvent('download', {timeout: 10000}), page.frameLocator('#preview').getByRole('link', {name: 'Evidence'}).click()]);
    assert.equal(readFileSync(await download.path(), 'utf8'), bytes);
  });
  await check('hosted flagship preview', async () => {
    const root = resolve('examples/openai-vs-anthropic'), paths = ['report.rstyle.yaml', 'README.md'];
    const visit = dir => { for (const entry of readdirSync(join(root, dir), {withFileTypes: true})) { const name = `${dir}/${entry.name}`; if (entry.isDirectory()) visit(name); else if (entry.isFile()) paths.push(name); } };
    for (const dir of ['assets', 'data', 'ledger']) visit(dir);
    const data = {}, files = {};
    for (const path of paths) {
      const content = readFileSync(join(root, path));
      files[path] = content.toString('base64');
      const mime = ({svg: 'image/svg+xml', png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', webp: 'image/webp'})[path.split('.').pop()];
      data[path] = mime ? `data:${mime};base64,${files[path]}` : content.toString('utf8');
    }
    delete files['assets/codex-cli.webp'];
    delete files['assets/claude-computer-use.jpg'];
    await publish('openai-vs-anthropic', readFileSync(join(root, 'report.rmd'), 'utf8'), data, files, paths);
    await page.goto(app + `/reports/${org}/openai-vs-anthropic/edit`);
    await page.frameLocator('#preview').getByRole('heading', {name: 'The Most Expensive Race Ever Run'}).first().waitFor({timeout: 60000});
  });
  await check('hosted failed-render diagnostic', async () => {
    await page.goto(app + `/reports/${key}/edit`);
    await page.frameLocator('#preview').getByRole('heading', {name: 'Links fixture'}).first().waitFor();
    await page.locator('#source').fill('---\ntitle: [unclosed\n---\n');
    await page.locator('#ed-banner:not([hidden])').waitFor();
    assert.match(await page.locator('#ed-banner-text').innerText(), /frontmatter\.yaml/);
  });
  }
  assert.deepEqual(failures, [], failures.join('\n'));
} catch (error) {
  throw new Error(String(error?.stack ?? error).replace(/(\/link\/)[\w-]+/g, '$1[redacted]'));
} finally {
  try { if (browser) await browser.close(); }
  finally { try { if (child?.pid && child.exitCode === null && child.signalCode === null) { const stopped = once(child, 'exit'); child.kill('SIGTERM'); await stopped; } } finally { rmSync(store, {recursive: true, force: true}); console.log(`Hosted editor journey: ${((Date.now() - started) / 1000).toFixed(1)} s`); } }
}
