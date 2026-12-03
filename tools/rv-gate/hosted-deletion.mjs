// Host reason (ARC-03): exercise "Delete my data" and "Delete my account" through the Account pages
// in a real browser, on a disposable hosted server on loopback with a synthetic person.
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {randomBytes} from 'node:crypto';
import {once} from 'node:events';
import {mkdirSync, mkdtempSync, rmSync} from 'node:fs';
import {createServer} from 'node:net';
import {tmpdir} from 'node:os';
import {join, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {chromium, errors} from 'playwright';
import {launchBrowser} from './lib/browser-launch.mts';

const {values} = parseArgs({options: {bin: {type: 'string'}}});
assert.ok(values.bin, '--bin must name the built RichView binary');
// Optional: save what a person sees, for design review (RV_SHOTS=<folder>, RV_VIEWPORT=390x844).
const shots = process.env.RV_SHOTS;
const [width, height] = (process.env.RV_VIEWPORT ?? '1280x900').split('x').map(Number);
if (shots) mkdirSync(shots, {recursive: true});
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
const store = mkdtempSync(join(tmpdir(), 'rv-hosted-deletion-'));
const password = randomBytes(24).toString('hex'), email = 'deleter@example.test';
const failures = [];
const started = Date.now();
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
  const context = await browser.newContext({viewport: {width, height}}), page = await context.newPage();
  // Nothing leaves loopback, and every address the page asks for is kept to look for the status key.
  const requested = [];
  await context.route('**/*', route => {
    const url = new URL(route.request().url());
    requested.push(route.request().url());
    return [app, reports].includes(url.origin) ? route.continue() : route.abort();
  });
  const shot = async name => { if (shots) await page.screenshot({path: join(shots, `${name}.png`), fullPage: true}); };

  // A synthetic person signs up through the disposable outbox and publishes one report.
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
  const link = (await dispatch.json()).body.match(/http:\/\/127\.0\.0\.1:\d+\/link\/[A-Za-z0-9_-]+/)?.[0];
  assert.ok(link, 'fixture signup link was returned by the local operator');
  await page.goto(link);
  await page.getByLabel('Name', {exact: true}).fill('Deletion fixture');
  await page.getByLabel('Password', {exact: true}).fill(password);
  await page.getByLabel('Confirm password').fill(password);
  await page.getByRole('button', {name: 'Create account'}).click();
  await page.getByRole('heading', {name: 'Reports', exact: true}).waitFor();
  // The editor page carries the organization and CSRF token a publish needs; it opens once the
  // person turns "Edit in the browser" on, on the Account page.
  await page.goto(app + '/account');
  const editing = page.getByRole('switch', {name: /Edit in the browser/});
  await Promise.all([page.waitForURL(/\/account\?m=editing/), editing.click()]);
  await page.goto(app + '/reports/new');
  const org = await page.locator('body').getAttribute('data-org');
  const csrf = await page.locator('body').getAttribute('data-csrf');
  assert.ok(org && csrf);
  const slug = 'deletion-fixture', key = `${org}/${slug}`;
  const source = `---\ntitle: Deletion fixture\ndescription: A synthetic report.\nversion: 1.0.0\nslug: ${slug}\n---\n\n# Deletion fixture\n\nThis report belongs to a synthetic person.\n`;
  const published = await page.request.post(app + '/api/reports', {headers: {'x-richview-csrf': csrf}, data: {
    slug, org, source, new: true, reportFolder: {root: 'fixture', source: 'report.rmd', files: ['report.rmd']}, data: {}, files: {},
  }});
  assert.equal(published.status(), 200, await published.text());
  // A draft kept in this browser, which closing the account must clear.
  await page.goto(app + '/account');
  await page.evaluate(() => { localStorage.setItem('rv-fixture-draft', 'unsaved words'); });

  await check('the Account page offers the two deletions apart from everyday settings', async () => {
    await page.getByRole('heading', {name: 'Delete your data or your account'}).waitFor();
    assert.equal(await page.getByRole('link', {name: 'Delete my data…'}).count(), 1);
    assert.equal(await page.getByRole('link', {name: 'Delete my account…'}).count(), 1);
    await shot('account');
  });

  await check('the top menu shows every tab, none cut off, at phone and desktop widths', async () => {
    for (const w of [320, 360, 390, width]) {
      await page.setViewportSize({width: w, height});
      await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
      const cut = await page.evaluate(() => [...document.querySelectorAll('.app-nav a')]
        .filter(link => link.getClientRects().length)
        .filter(link => { const r = link.getBoundingClientRect(); return r.left < 0 || r.right > document.documentElement.clientWidth; })
        .map(link => link.textContent.trim()));
      assert.deepEqual(cut, [], `tabs cut off at ${w} px`);
      assert.equal(await page.locator('.app-nav a[aria-current="page"]').count(), 1, `the current tab shows at ${w} px`);
    }
    await page.setViewportSize({width, height});
  });

  await check('delete my data: the plan, then the password, then the exact words', async () => {
    await page.getByRole('link', {name: 'Delete my data…'}).click();
    await page.getByRole('heading', {name: 'Delete my data', level: 1}).waitFor();
    // The plan names the report and what stays, and nothing can be confirmed before the password.
    const plan = await page.locator('.del-step').first().innerText();
    assert.ok(plan.includes(slug) && plan.includes('Deletion fixture'), 'the plan lists the report by its title and its address');
    assert.match(await page.locator('main').innerText(), /shared organization reports/i);
    assert.equal(await page.locator('input[name=confirmation]').count(), 0);
    await shot('data-before-verify');
    await page.getByLabel('Your password').fill('not the password');
    await page.getByRole('button', {name: 'Confirm with my password'}).click();
    await page.getByText('That password is not right').waitFor();
    assert.equal(await page.locator('input[name=confirmation]').count(), 0);
    await shot('data-wrong-password');
    await page.getByLabel('Your password').fill(password);
    await page.getByRole('button', {name: 'Confirm with my password'}).click();
    await page.locator('input[name=confirmation]').waitFor();
    assert.match(await page.locator('main').innerText(), /You confirmed it is you/);
    await shot('data-verified');
    // Other words delete nothing.
    await page.locator('input[name=confirmation]').fill('yes');
    await page.getByRole('button', {name: 'Delete my data', exact: true}).click();
    await page.getByText('Nothing was deleted').waitFor();
    await shot('data-wrong-words');
    await page.locator('input[name=confirmation]').fill('Delete my data');
    await page.getByRole('button', {name: 'Delete my data', exact: true}).click();
    await page.getByRole('heading', {name: 'Your data is deleted'}).waitFor();
    assert.match(await page.locator('main').innerText(), /1 report was deleted/);
    await shot('data-done');
    // The account is still open and has nothing left for this action to delete.
    await page.goto(app + '/account/delete-data');
    await page.getByText('nothing here to delete').waitFor();
    const gone = await page.request.get(`${app}/api/reports/${key}`);
    assert.ok([404, 410].includes(gone.status()), `the deleted report answers ${gone.status()}`);
  });

  await check('delete my account: the verification still counts, the key is shown once and the browser is cleared', async () => {
    await page.goto(app + '/account');
    await page.getByText('You confirmed it is you.').waitFor();
    await page.getByRole('link', {name: 'Delete my account…'}).click();
    await page.getByRole('heading', {name: 'Delete my account', level: 1}).waitFor();
    assert.match(await page.locator('main').innerText(), /only member/);
    await page.locator('input[name=confirmation]').waitFor();
    await shot('account-verified');
    await page.locator('input[name=confirmation]').fill('delete my account');
    await page.getByRole('button', {name: 'Delete my account', exact: true}).click();
    await page.getByRole('heading', {name: 'Your account is closed'}).waitFor();
    await shot('account-done');
    const text = await page.locator('main, body').first().innerText();
    assert.match(text, /not finished yet/);
    assert.doesNotMatch(text, /GDPR|everything is gone|immediately/i);
    const token = await page.locator('#status-key').inputValue();
    assert.match(token, /^rvd_[\w-]{43}$/);
    // The key lives in the page body only: not in the address, not in any request address.
    assert.ok(!page.url().includes(token));
    assert.ok(!requested.some(url => url.includes(token)), 'no address carries the status key');
    // The person is signed out and the browser's drafts are gone.
    assert.equal(await page.evaluate(() => localStorage.getItem('rv-fixture-draft')), null);
    await page.goto(app + '/account');
    await page.getByRole('button', {name: 'Sign in', exact: true}).waitFor();
    await page.locator('#email').fill(email);
    await page.locator('#password').fill(password);
    await page.getByRole('button', {name: 'Sign in', exact: true}).click();
    assert.equal(await page.getByRole('heading', {name: 'Reports', exact: true}).count(), 0, 'a closed account cannot sign in');
    // The status page takes the key from a body, and says only what it knows.
    const asked = await page.request.get(`${app}/account/deletion-status`);
    assert.equal(asked.status(), 200);
    assert.match(asked.headers()['cache-control'] ?? '', /no-store/);
    const deadline = Date.now() + 150_000;
    let said = '';
    for (;;) {
      const answer = await page.request.post(`${app}/account/deletion-status`, {form: {token}});
      assert.equal(answer.status(), 200);
      assert.match(answer.headers()['cache-control'] ?? '', /no-store/);
      said = await answer.text();
      if (said.includes('No record for this key') || Date.now() > deadline) break;
      assert.match(said, /Still being removed/);
      // While it is pending, checking again is one click: the page carries the key in a hidden field.
      assert.match(said, /type="hidden" name="token" value="rvd_/);
      await new Promise(done => setTimeout(done, 5000));
    }
    assert.match(said, /No record for this key/, 'the removal finished within two and a half minutes');
    assert.match(said, /does not prove that everything is gone/);
  });
  assert.deepEqual(failures, [], failures.join('\n'));
} catch (error) {
  throw new Error(String(error?.stack ?? error).replace(/(\/link\/)[\w-]+/g, '$1[redacted]').replace(/rvd_[\w-]+/g, 'rvd_[redacted]'));
} finally {
  try { if (browser) await browser.close(); }
  finally { try { if (child?.pid && child.exitCode === null && child.signalCode === null) { const stopped = once(child, 'exit'); child.kill('SIGTERM'); await stopped; } } finally { rmSync(store, {recursive: true, force: true}); console.log(`Hosted deletion journey: ${((Date.now() - started) / 1000).toFixed(1)} s`); } }
}
