// The instance of app.ts that `dataActor` keeps on a page: its state, its timers, its sockets and
// what ends them.
import { afterAll, beforeAll, expect, test } from 'bun:test';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { webPublisher } from './support/browser.mjs';
import { withPublicationHost } from './route-loading/publication-host.mjs';
import { suiteBrowser } from '../../tools/browser/launch.mjs';

const root = mkdtempSync(join(tmpdir(), 'exact-client-'));
let browser, server, site;
const sockets = [];

const CONTRACT = `routes nav:
  home "/" Home
  detail "/detail/:id" Detail

component App:
  state ratio = 0
  resource items = list() as shape string else empty()
  resource other = plain() as shape string else empty()
  mutation saved as shape string refreshes items
  mutation held as shape string
  action follow(url: string):
    nav = go(nav, url)
  action save(text: string):
    send saved = add(text)
  action wait:
    send held = hold()
  action leave:
    nav = reset(nav, path("home"))
    send saved = add("after")
  action refuse:
    nav = reset(nav, path("home"))
    send saved = add("refused")
    ratio = 1 / 0
  view:
    main navigationKey=\`\${top(nav).id}\` navigate=follow:
      text items testId="items"
      text other testId="other"
      text (match saved { case some(s) => s, case none => "" }) testId="saved"
      match failure(held):
        some(f):
          text f.message testId="held"
        none:
          text "waiting"
      button "Save" press=save("milk")
      button "Wait" press=wait
      button "Later" press=save("later")
      button "Every" press=save("every")
      button "Connect" press=save("connect")
      button "Elsewhere" press=save("elsewhere")
      button "Leave" press=leave
      button "Refuse" press=refuse
      outlet

component Home:
  view:
    link "Open" href=path("detail", "7")

component Detail:
  props:
    id: string
  view:
    text id testId="detail"
`;

const source = port => `export const grants = "net.websocket ws://127.0.0.1:${port}"
type Row = { readonly text: string }
const store: Row[] = []
let socket: WebSocket | undefined
let retry: ReturnType<typeof setTimeout> | undefined
let drops = 0

function connect(url: string) {
  socket = new WebSocket(url, "v1")
  socket.onopen = () => socket?.send("hello " + drops)
  socket.onmessage = ({ data }) => { store.push({ text: String(data) }) }
  socket.addEventListener("error", (event) => { store.push({ text: (event as unknown as { message: string }).message }) })
  socket.onclose = ({ code }) => {
    store.push({ text: "closed " + code })
    if (drops++ < 5) retry = setTimeout(() => connect(url), 20)
  }
}

export function add(text: string): string {
  if (text === "later") retry = setTimeout((word: string) => { throw new Error(word) }, 300, "a retired timer ran")
  else if (text === "every") setInterval(() => { store.push({ text: "tick" }) }, 20)
  else if (text === "connect") connect("ws://127.0.0.1:${port}/feed")
  else if (text === "elsewhere") { drops = 9; connect("ws://localhost:${port}/feed") }
  else store.push({ text })
  return text
}
export function list(): string { return store.map((row) => row.text).join(",") }
export function hold(): Promise<string> { return new Promise(() => {}) }

let calls = 0
export function plain(): string {
  calls++
  try { setTimeout(() => {}, 0); return "a timer" } catch (error) { return calls + " " + (error as Error).name }
}
`;

function app(name, manifest = {}, files = {}) {
  const dir = join(root, name);
  mkdirSync(dir, { recursive: true });
  const written = {
    'app.contract': CONTRACT,
    'app.ts': source(server.port),
    'app.json': JSON.stringify({
      app: { id: 'org.example.client', name: 'Client' },
      dataActor: { scope: 'session-reset', sources: ['add', 'list', 'hold'] },
      ...manifest,
    }),
    ...files,
  };
  for (const [file, text] of Object.entries(written)) writeFileSync(join(dir, file), text);
  return dir;
}

function build(dir, ...flags) {
  const run = Bun.spawnSync([webPublisher(process.env.EXACT_BIN), '--static-web', 'build', dir, '--out', join(dir, 'site'), ...flags]);
  return { ok: run.exitCode === 0, text: run.stdout.toString() + run.stderr.toString(), site: join(dir, 'site') };
}

function published(dir, ...flags) {
  const out = build(dir, ...flags);
  expect(out.ok, out.text).toBe(true);
  return out.site;
}

beforeAll(async () => {
  server = Bun.serve({
    hostname: '127.0.0.1', port: 0,
    async fetch(request, server) {
      const path = new URL(request.url).pathname;
      if (path === '/feed') return server.upgrade(request, { headers: { 'Sec-WebSocket-Protocol': 'v1' } }) ? undefined : new Response(null, { status: 400 });
      if (path === '/away') return new Response('<title>Away</title>', { headers: { 'content-type': 'text/html' } });
      const file = Bun.file(join(site, path));
      return new Response(await file.exists() ? file : Bun.file(join(site, 'index.html')));
    },
    websocket: {
      open(socket) { sockets.push(socket); socket.data = { heard: [], code: null }; },
      message(socket, data) { socket.data.heard.push(data); socket.send('from server'); },
      close(socket, code) { socket.data.code = code; },
    },
  });
  browser = await suiteBrowser();
});
afterAll(async () => {
  await browser?.close();
  server?.stop(true);
  rmSync(root, { recursive: true, force: true });
});

const live = () => sockets.filter(socket => socket.data.code === null).length;
async function until(what, check) {
  for (const end = Date.now() + 5000; ;) {
    if (await check()) return;
    if (Date.now() > end) throw Error('Timed out: ' + what);
    await Bun.sleep(10);
  }
}

async function open(run, from = browser) {
  sockets.length = 0;
  const context = await from.newContext(), page = await context.newPage();
  page.setDefaultTimeout(5000);
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  const press = name => page.getByRole('button', { name, exact: true }).click();
  const items = () => page.getByTestId('items').textContent();
  // The screen shows what the client holds when a source next returns it.
  const shows = (what, check) => until(what, async () => { await press('Save'); return check(await items()); });
  try {
    await page.goto(server.url.href);
    await run({ page, press, items, shows, errors });
  } finally { await context.close(); }
}

for (const trusted of [false, true]) for (const development of [false, true]) {
  const kind = `${trusted ? 'trusted ' : ''}${development ? 'development' : 'release'}`;
  test(`a ${kind} page keeps one client until navigation is reset`, async () => {
    site = published(app(kind.replace(' ', '-'), trusted ? { modules: ['app-sources'] } : {}), ...(development ? ['--dev'] : []));
    await open(async ({ page, press, items, shows, errors }) => {
      await press('Save');
      await press('Save');
      await until('both rows', async () => await items() === 'milk,milk');
      // A source that `dataActor` does not name has neither this state nor the timers.
      expect(await page.getByTestId('other').textContent()).toBe('1 ReferenceError');

      await page.getByRole('link', { name: 'Open' }).click();
      await page.getByTestId('detail').waitFor();
      await press('Save');
      await until('the rows after a push', async () => await items() === 'milk,milk,milk');
      await page.goBack();

      await press('Refuse');
      await press('Save');
      await until('the rows after a refused reset', async () => (await items()).startsWith('milk,milk,milk,milk'));

      await press('Connect');
      await until('a connection', () => sockets[0]?.data.heard.length === 1);
      expect(sockets[0].data.heard).toEqual(['hello 0']);
      await shows('the message', text => text.includes('from server'));
      sockets[0].close(4001, 'drop');
      await until('a second connection', () => sockets[1]?.data.heard[0] === 'hello 1');
      await shows('the close', text => text.includes('closed 4001'));

      await press('Wait');
      const seen = errors.length;
      await press('Later');
      await press('Leave');
      await until('the new client', async () => await items() === 'after');
      await page.getByTestId('held').getByText('[js:retired]').waitFor();
      await until('the end of the old connection', () => sockets[1].data.code === 1000);
      // The timer of the old client was due after 300 ms.
      await Bun.sleep(400);
      await press('Save');
      await until('no row of the old client', async () => await items() === 'after,milk');
      expect(sockets.length).toBe(2);
      expect(errors.slice(seen)).toEqual([]);

      await press('Every');
      await shows('an interval', text => text.includes('tick,tick') || text.split('tick').length > 3);
      await press('Leave');
      await until('the client without the interval', async () => await items() === 'after');
    });
  }, 30000);
}

const GUARDED = `routes nav:
  notes "/" Notes:
    when signedIn else redirect login
  login "/login" Login

component App:
  state me = "ada" persist
  derive signedIn = me != ""
  mutation saved as shape string
  action connect:
    send saved = add("connect")
  action leave:
    me = ""
    nav = reset(nav, path("login"))
  view:
    main:
      button "Connect" press=connect
      button "Leave" press=leave
      outlet

component Notes:
  view:
    text "Notes"

component Login:
  view:
    text "Sign in"
`;

test('each tab has its own client, and a sign-out ends both', async () => {
  site = published(app('tabs', { dataActor: { scope: 'session-reset', sources: ['add'] } }, { 'app.contract': GUARDED }));
  await open(async ({ page, press }) => {
    const other = await page.context().newPage();
    await other.goto(server.url.href);
    await press('Connect');
    await other.getByRole('button', { name: 'Connect' }).click();
    await until('a connection for each tab', () => live() === 2);
    await press('Leave');
    await other.getByText('Sign in').waitFor();
    await until('no connection', () => live() === 0);
    expect(sockets.map(socket => socket.data.code)).toEqual([1000, 1000]);
  });
}, 15000);

test('an origin without a grant fails inside the client', async () => {
  site = published(app('refused'));
  await open(async ({ press, shows }) => {
    await press('Elsewhere');
    await shows('the reason', text => text.includes(`Add \`net.websocket ws://localhost:${server.port}\` to the grants of app.ts`) && text.includes('closed 1006'));
    expect(sockets.length).toBe(0);
  });
}, 15000);

test('a page that the browser kept has one live connection after the return', async () => {
  site = published(app('kept'));
  const caching = await suiteBrowser('chromium', { needs: ['bfcache'], ignoreDefaultArgs: ['--disable-back-forward-cache'] });
  await open(async ({ page, press, items, shows }) => {
    await press('Save');
    await press('Connect');
    await until('a connection', () => sockets.length === 1);
    await page.evaluate(() => { globalThis.kept = true; });
    await page.goto(server.url.href + 'away');
    await until('no connection while away', () => live() === 0);
    // A page from the cache has no `load` event.
    await page.goBack({ waitUntil: 'commit' });
    expect(await page.evaluate(() => globalThis.kept)).toBe(true);
    await shows('the lost connection', text => text.includes('closed 1006'));
    await until('one connection', () => live() === 1);
    expect(sockets.length).toBe(2);
    expect(await items()).toStartWith('milk');
  }, caching).finally(() => caching.close());
}, 15000);

test('a page that lists its connections admits the granted sockets', async () => {
  const origin = 'https://api.example.com', grant = `net.websocket ws://127.0.0.1:${server.port}`;
  const text = source(server.port).replace(`"${grant}"`, () => `\`${grant}\nnet.websocket wss://*.example.com\nnet.websocket wss:\``);
  site = join(app('policy', { host: { web: { csp: { 'connect-src': [origin] } } } }, { 'app.ts': text }), 'site');
  const built = build(join(root, 'policy'), '--json');
  expect(built.ok, built.text).toBe(true);
  writeFileSync(site + '.json', built.text);
  await withPublicationHost(site, async url => {
    await open(async ({ page, press }) => {
      const answer = await page.goto(url);
      expect(answer.headers()['content-security-policy']).toContain(`connect-src 'self' ${origin} ws://127.0.0.1:${server.port} wss://*.example.com wss:`);
      await press('Connect');
      await until('a connection under the policy', () => sockets[0]?.data.heard.length === 1);
    });
  });
}, 15000);

test('the build refuses what a client on the web cannot do', () => {
  const words = "export const grants = 'net.websocket local-network'\nexport function add(t: string) { return t }\nexport function list() { return '' }\nexport function hold() { return '' }\nexport function plain() { return '' }";
  const refused = (name, reason, manifest, files) => {
    const out = build(app(name, manifest, files));
    expect(out.ok).toBe(false);
    expect(out.text).toContain(reason);
  };
  refused('baked', 'A session actor cannot run during render=build', {}, { 'app.contract': CONTRACT.replace('"/detail/:id" Detail', '"/detail/:id" Detail\n  notfound render=build') });
  refused('network', 'local network', {}, { 'app.ts': words });
  refused('undeclared', 'WebSocket', { dataActor: undefined }, { 'app.ts': words.replace('net.websocket local-network', 'clock').replace("return ''", "return new WebSocket('wss://a.example').url") });
}, 15000);
