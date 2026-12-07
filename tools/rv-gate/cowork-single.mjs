// Host reason (ARC-03): exercise a single-organization server in a real browser on loopback.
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
import {localIssuer} from './lib/cowork-issuer.mjs';

const {values} = parseArgs({options: {bin: {type: 'string'}}});
assert.ok(values.bin, '--bin must name the built RichView binary');
async function port() {
  const holder = createServer();
  await new Promise(done => holder.listen(0, '127.0.0.1', done));
  const value = holder.address().port;
  await new Promise(done => holder.close(done));
  return value;
}
const pa = await port();
let pr = await port();
while (pr === pa) pr = await port();
const app = `http://127.0.0.1:${pa}`, reports = `http://localhost:${pr}`;
const store = mkdtempSync(join(tmpdir(), 'rv-cowork-single-'));
const password = randomBytes(24).toString('hex');
const email = 'admin@example.test', reader = 'reader@example.test', slug = 'orders-by-month';
const caseErrors = [];
async function check(name, run) {
  try { await run(); console.log(`PASS ${name}`); }
  catch (error) { caseErrors.push(`${name}: ${String(error?.message ?? error)}`); }
}
let issuer, child, browser, spawnError, logs = '';
try {
  issuer = await localIssuer();
  child = spawn(resolve(values.bin), ['server', '--port', String(pa), '--report-port', String(pr), '--public-url', app, '--report-origin', reports, '--data-dir', store], {
    env: {...Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith('RICHVIEW_'))), ...issuer.env},
    stdio: ['ignore', 'ignore', 'pipe'],
  });
  child.on('error', error => { spawnError = error; });
  child.stderr.on('data', chunk => { logs += chunk; });
  let ready = false;
  for (let n = 0; n < 120; n++) {
    if (spawnError) throw spawnError;
    if (child.exitCode !== null || child.signalCode !== null) throw new Error('Single-organization server exited before both listeners were ready');
    const healthy = await Promise.all([app, reports].map(base => fetch(base + '/health').then(r => r.ok).catch(() => false)));
    if (healthy.every(Boolean)) { ready = true; break; }
    await new Promise(done => setTimeout(done, 250));
  }
  assert.ok(ready, 'both loopback listeners must become healthy');
  const links = [...logs.matchAll(/http:\/\/127\.0\.0\.1:\d+\/start#[\w-]{43}/g)].map(match => match[0]);
  assert.equal(links.length, 1, 'first start prints one setup link');
  browser = await launchBrowser(chromium, {headless: true}, {TimeoutError: errors.TimeoutError});
  const admin = await browser.newContext(), page = await admin.newPage();
  await page.goto(links[0]);
  await page.locator('#setup-organization').fill('Northline Studio');
  await page.locator('#setup-name').fill('Morgan Ellis');
  await page.locator('#setup-email').fill(email);
  await page.locator('#setup-password').fill(password);
  await page.getByRole('button', {name: 'Create administrator'}).click();
  await page.getByRole('button', {name: 'Sign in', exact: true}).waitFor();
  await page.locator('#email').fill(email);
  await page.locator('#password').fill(password);
  await page.getByRole('button', {name: 'Sign in', exact: true}).click();
  await page.getByRole('heading', {name: 'Reports', exact: true}).waitFor();
  await page.getByRole('link', {name: 'People and roles'}).click();
  await page.getByRole('link', {name: 'Invite people', exact: true}).click();
  const form = page.locator('form#invite');
  await form.locator('[name=email]').fill(reader);
  await form.locator('label[for="invite-role-reader"]').click();
  await form.getByRole('button', {name: 'Create invitation link'}).click();
  await page.getByRole('heading', {name: 'Invitation ready'}).waitFor();
  const invite = await page.locator('figure.docs-code code').textContent();
  assert.ok(invite);
  const joining = await browser.newContext(), joinPage = await joining.newPage();
  await joinPage.goto(invite);
  await joinPage.getByRole('heading', {name: 'Accept your invitation'}).waitFor();
  await joinPage.locator('#setup-name').fill('Alex Rivera');
  await joinPage.locator('#setup-password').fill(password);
  await joinPage.getByRole('button', {name: 'Create account', exact: true}).click();
  await joinPage.getByRole('button', {name: 'Sign in', exact: true}).waitFor();
  assert.equal((await joining.request.post(app + '/start', {form: {token: new URL(invite).hash.slice(1)}})).status(), 404);
  // Editing in the browser is an experiment, off until the person turns it on: New report gives
  // the words for their agent, and the switch on Account opens the editor to them.
  await page.goto(app + '/new-report');
  await page.getByText('Ask your agent', {exact: true}).waitFor();
  assert.equal(await page.locator('#source').count(), 0);
  await page.goto(app + '/account');
  const editing = page.getByRole('switch', {name: /Edit in the browser/});
  assert.equal(await editing.getAttribute('aria-checked'), 'false');
  await editing.click();
  await page.getByText('Editing in the browser is on.', {exact: false}).waitFor();
  assert.equal(await page.getByRole('switch', {name: /Edit in the browser/}).getAttribute('aria-checked'), 'true');
  await page.goto(app + '/');
  await page.getByRole('link', {name: 'New report', exact: true}).click();
  await page.waitForFunction(() => document.querySelector('#source')?.value.includes('Orders by month'));
  await page.frameLocator('#preview').locator('h1').first().waitFor();
  await page.locator('#ed-save').click();
  await page.locator('#ed-slug').fill(slug);
  const version = await page.locator('#ed-version').inputValue();
  await page.locator('#ed-pop-go').click();
  await page.locator('#ed-toast:not([hidden])').waitFor({timeout: 50000});
  assert.equal(new URL(page.url()).pathname, `/reports/${slug}/edit`);
  await check('editor share address', async () => {
  await page.locator('#ed-share').click();
  assert.equal(new URL(page.url()).pathname, `/reports/${slug}`);
  assert.equal(await page.getByRole('textbox', {name: 'Link to this report'}).inputValue(), reports + `/r/${slug}`);
  });
  await check('cross-site report link keeps a valid app session', async () => {
    await admin.clearCookies({name: 'rv_report'});
    await page.route('https://outside.test/**', route => route.fulfill({
      status: 200, contentType: 'text/html', body: `<a href="${reports}/r/${slug}">Shared report</a>`,
    }));
    await page.goto('https://outside.test/');
    await page.getByRole('link', {name: 'Shared report'}).click();
    if (await page.getByRole('link', {name: 'Open report', exact: true}).count()) {
      await page.getByRole('link', {name: 'Open report', exact: true}).click();
    }
    await page.locator('article.rv-report').waitFor({timeout: 15000});
    assert.equal(new URL(page.url()).origin, reports);
  });
  await check('cross-site report link asks a signed-out person to sign in', async () => {
    const visitor = await browser.newContext(), visitorPage = await visitor.newPage();
    try {
      await visitorPage.route('https://outside.test/**', route => route.fulfill({
        status: 200, contentType: 'text/html', body: `<a href="${reports}/r/${slug}">Shared report</a>`,
      }));
      await visitorPage.goto('https://outside.test/');
      await visitorPage.getByRole('link', {name: 'Shared report'}).click();
      if (await visitorPage.getByRole('link', {name: 'Open report', exact: true}).count()) {
        await visitorPage.getByRole('link', {name: 'Open report', exact: true}).click();
      }
      await visitorPage.getByRole('button', {name: 'Sign in', exact: true}).waitFor({timeout: 15000});
    } finally { await visitor.close(); }
  });
  await check('app open report uses the signed-in session', async () => {
    await admin.clearCookies({name: 'rv_report'});
    await page.goto(app + `/reports/${slug}`);
    await page.getByRole('link', {name: 'Open report', exact: true}).click();
    await page.locator('article.rv-report').waitFor({timeout: 15000});
    // FEA-RP-03: a self-hosted server adds no bar of its own, so the report shows its own, and it stays at the top of the window while the reader scrolls, down and back up.
    const bar = page.locator('.rv-report__bar[data-live]');
    await bar.waitFor({timeout: 15000});
    await page.evaluate(() => { const room = document.createElement('div'); room.style.height = '5000px'; document.body.append(room); });
    const tops = [];
    for (const y of [0, 700, 2500, 1200, 300, 0]) {
      await page.evaluate(top => window.scrollTo({top, behavior: 'instant'}), y);
      await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
      tops.push(await bar.evaluate(node => Math.round(node.getBoundingClientRect().top * 10) / 10));
    }
    assert.deepEqual(tops, [0, 0, 0, 0, 0, 0], `the bar stays at the top of the window: ${tops}`);
    assert.equal(await bar.evaluate(node => getComputedStyle(node).boxShadow), 'none', 'the pinned bar casts no shadow');
  });
  await page.goto(app + '/account');
  await page.getByRole('button', {name: 'Connect organization sign-in'}).click();
  await page.getByText('Organization sign-in connected.').waitFor();
  const oidc = await browser.newContext(), signed = await oidc.newPage();
  await signed.goto(app + '/');
  await signed.getByRole('link', {name: 'Sign in with your organization'}).click();
  await signed.getByRole('heading', {name: 'Reports', exact: true}).waitFor();
  await oidc.close();
  await page.goto(app + `/reports/${slug}`);
  // The report page folds People under one line (Daniel, 4 Dec): open it as a reader would.
  await page.locator('details#people > summary').click();
  const share = page.locator(`form[action="/ui/reports/${slug}/people"]`);
  await share.locator('input[name=email]').fill(reader);
  await share.getByRole('button').click();
  await page.getByText(reader, {exact: true}).first().waitFor();
  const read = await browser.newContext(), readPage = await read.newPage();
  const versionPath = `/r/${slug}/v/${version}`;
  await readPage.goto(app + '/?next=' + encodeURIComponent(versionPath));
  await readPage.locator('#email').fill(reader);
  await readPage.locator('#password').fill(password);
  await readPage.getByRole('button', {name: 'Sign in', exact: true}).click();
  await readPage.locator('article.rv-report').waitFor();
  assert.equal(new URL(readPage.url()).pathname, versionPath);
  assert.equal(new URL(readPage.url()).origin, reports);
  const style = await readPage.locator('head style').first().textContent();
  const font = style?.match(/\/_rv\/[a-f0-9]{64}\.woff2/)?.[0];
  assert.ok(font, 'the rendered report names its bundled font');
  assert.equal((await read.request.get(reports + font)).status(), 200);
  assert.equal((await read.request.get(app + font)).status(), 404);
  await readPage.goto(app + '/');
  assert.equal(await readPage.getByRole('link', {name: 'New report', exact: true}).count(), 0);
  assert.equal((await read.request.get(app + '/governance')).status(), 403);
  await readPage.goto(app + `/reports/${slug}/edit`);
  assert.equal(new URL(readPage.url()).pathname, `/reports/${slug}`);
  const redirect = await read.request.get(app + `/r/${slug}`, {maxRedirects: 0});
  assert.equal(redirect.status(), 303);
  assert.equal(new URL(redirect.headers().location, app).origin, reports);
  assert.equal((await read.request.get(reports + '/governance')).status(), 404);
  // A published media input lives in data; it need not also be a downloadable linked file.
  await page.goto(app + '/reports/new');
  const session = await page.request.get(app + '/api/session');
  assert.equal(session.status(), 200);
  const {csrf} = await session.json();
  assert.equal(typeof csrf, 'string');
  assert.ok(csrf);
  const pixel = 'iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEUlEQVR4nGMQERH5D8IMMAYAJtwE7SIJj3sAAAAASUVORK5CYII=';
  const picture = 'https://images.unsplash.com/photo-fixture';
  await page.route('https://images.unsplash.com/**', route => route.fulfill({status: 200, contentType: 'image/png', body: Buffer.from(pixel, 'base64')}));
  const source = `---\ntitle: Media fixture\ndescription: A local media fixture.\nversion: 1.0.0\nslug: media-fixture\ntitle_image: {src: cover.png, alt: Cover}\n---\n\n# Media fixture\n\n\`\`\`image\nsrc: ${picture}\nalt: Photo\ncredit: {author: Ada, author_url: 'https://unsplash.com/@ada'}\n\`\`\`\n`;
  await check('stored media and Unsplash photo', async () => {
  const published = await page.request.post(app + '/api/reports', {headers: {'x-richview-csrf': csrf}, data: {
    slug: 'media-fixture', source, new: true,
    reportFolder: {root: 'fixture', source: 'report.rmd', files: ['report.rmd', 'cover.png']},
    data: {'cover.png': `data:image/png;base64,${pixel}`}, files: {},
  }});
  assert.equal(published.status(), 200, await published.text());
  await page.goto(app + '/reports/media-fixture/edit');
  await page.frameLocator('#preview').getByRole('heading', {name: 'Media fixture'}).first().waitFor({timeout: 15000});
  await page.frameLocator('#preview').locator(`img[src="${picture}"]`).waitFor();
  assert.ok(await page.frameLocator('#preview').locator('img[alt="Photo"]').evaluate(async img => {
    await img.decode();
    return img.naturalWidth;
  }));
  });
  await check('editor preview external and report-file links', async () => {
    const linked = `---\ntitle: Links fixture\ndescription: Local link fixture.\nversion: 1.0.0\nslug: links-fixture\n---\n\n# Links fixture\n\n[External source](https://example.test/source)\n\n[Evidence](evidence.csv)\n\n\`\`\`image\nsrc: ${picture}\nalt: Photo\ncredit: {author: Ada, author_url: 'https://unsplash.com/@ada'}\n\`\`\`\n`;
    const bytes = 'measure,value\na,1\n';
    const response = await page.request.post(app + '/api/reports', {headers: {'x-richview-csrf': csrf}, data: {
      slug: 'links-fixture', source: linked, new: true,
      reportFolder: {root: 'links', source: 'report.rmd', files: ['report.rmd', 'evidence.csv']},
      files: {'evidence.csv': Buffer.from(bytes).toString('base64')},
    }});
    assert.equal(response.status(), 200, await response.text());
    await page.context().route('https://example.test/**', route => route.fulfill({status: 200, contentType: 'text/html', body: 'Local external source'}));
    await page.goto(app + '/reports/links-fixture/edit');
    const frame = page.frameLocator('#preview');
    await frame.getByRole('link', {name: 'External source'}).waitFor();
    await frame.locator('html[data-rv-runtime="started"]').waitFor();
    await check('Unsplash photo loads in preview', async () => {
      assert.ok(await frame.locator('img[alt="Photo"]').evaluate(async img => {
        await img.decode();
        return img.naturalWidth;
      }));
    });
    await check('external preview link opens a new tab', async () => {
      const [opened] = await Promise.all([
        page.context().waitForEvent('page', {timeout: 10000}),
        frame.getByRole('link', {name: 'External source'}).click(),
      ]);
      try {
        await opened.getByText('Local external source').waitFor();
        assert.equal(await opened.evaluate(() => window.opener === null), true);
        assert.equal(page.url(), app + '/reports/links-fixture/edit');
      } finally { await opened.close(); }
    });
    await page.goto(app + '/reports/links-fixture/edit');
    await frame.locator('html[data-rv-runtime="started"]').waitFor();
    await check('preview report-file link downloads the held file', async () => {
      const [received] = await Promise.all([
        page.waitForEvent('download', {timeout: 10000}),
        frame.getByRole('link', {name: 'Evidence'}).click(),
      ]);
      assert.equal(readFileSync(await received.path(), 'utf8'), bytes);
      assert.equal(page.url(), app + '/reports/links-fixture/edit');
    });
    await check('published report keeps its normal link behavior', async () => {
      await page.goto(app + '/r/links-fixture');
      await page.locator('article.rv-report').waitFor();
      assert.equal(await page.locator('meta[name="richview-editor-preview"]').count(), 0);
      await Promise.all([
        page.waitForURL('https://example.test/source'),
        page.getByRole('link', {name: 'External source'}).click(),
      ]);
    });
  });
  await check('flagship preview', async () => {
  // The committed flagship carries a style, charts, linked files and local media together.
  const root = resolve('examples/openai-vs-anthropic');
  const paths = ['report.rstyle.yaml', 'README.md'];
  const visit = dir => {
    for (const entry of readdirSync(join(root, dir), {withFileTypes: true})) {
      const name = `${dir}/${entry.name}`;
      if (entry.isDirectory()) visit(name);
      else if (entry.isFile()) paths.push(name);
    }
  };
  for (const dir of ['assets', 'data', 'ledger']) visit(dir);
  const data = {}, files = {};
  for (const path of paths) {
    const bytes = readFileSync(join(root, path));
    files[path] = bytes.toString('base64');
    const mime = ({svg: 'image/svg+xml', png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', webp: 'image/webp'})[path.split('.').pop()];
    data[path] = mime ? `data:${mime};base64,${files[path]}` : bytes.toString('utf8');
  }
  // These are rendered images, not linked downloads, so the publisher sends them only in data.
  delete files['assets/codex-cli.webp'];
  delete files['assets/claude-computer-use.jpg'];
  const flagship = await page.request.post(app + '/api/reports', {headers: {'x-richview-csrf': csrf}, data: {
    slug: 'openai-vs-anthropic', source: readFileSync(join(root, 'report.rmd'), 'utf8'), new: true,
    reportFolder: {root: 'flagship', source: 'report.rmd', files: ['report.rmd', ...paths]}, data, files,
  }});
  assert.equal(flagship.status(), 200, await flagship.text());
  await page.goto(app + '/reports/openai-vs-anthropic/edit');
  await page.frameLocator('#preview').getByRole('heading', {name: 'The Most Expensive Race Ever Run'}).first().waitFor({timeout: 60000});
  });
  await check('render diagnostic in banner', async () => {
  await page.goto(app + `/reports/${slug}/edit`);
  await page.frameLocator('#preview').locator('h1').first().waitFor();
  await page.locator('#source').fill('---\ntitle: [unclosed\n---\n');
  await page.locator('#ed-banner:not([hidden])').waitFor();
  assert.match(await page.locator('#ed-banner-text').innerText(), /frontmatter\.yaml/);
  });
  assert.deepEqual(caseErrors, [], caseErrors.join('\n'));
  console.log('PASS single-organization setup, invitation, reader, editing switch, save, sharing, OIDC and split listeners');
} catch (error) {
  // A browser error can include the one-time link; never put its token in gate logs.
  throw new Error(String(error?.stack ?? error).replace(/(\/start#)[\w-]{43}/g, '$1[redacted]'));
} finally {
  try {
    if (browser) await browser.close();
  } finally {
    try {
      if (child?.pid && child.exitCode === null && child.signalCode === null) { const stopped = once(child, 'exit'); child.kill('SIGTERM'); await stopped; }
    } finally {
      try { if (issuer) await issuer.close(); }
      finally { rmSync(store, {recursive: true, force: true}); }
    }
  }
}
