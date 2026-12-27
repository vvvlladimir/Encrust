// Watches a print on the stand-in board of board.mjs: the picture of it, one the board keeps from
// the page, and a thread lost beside the watch must each leave the window following the print.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { board } from './board.mjs';

const PRINTER = new URL('../../../assets/profiles/printers/elegoo-saturn-4-ultra.toml', import.meta.url);
// The window asks for a status every 3 s; this many more after the picture is a watch that lives.
const MORE = 3;
const WAIT_MS = 40_000;

// The first two errands are the scan and the watch; the third is the picture.
const PICTURE = 2;
const TRAP = "throw new WebAssembly.RuntimeError('unreachable')";

// `losing` is what is run on the picture's thread as it starts, to end it as a trap would.
const CASES = [
  { name: 'a print with its picture', cors: true },
  { name: 'a print whose picture the page may not read', cors: false },
  { name: 'a print whose picture fails', cors: true, losing: TRAP },
  // Kept from the board's picture, it waits on private storage for the one the page kept.
  { name: 'a print whose picture fails after a wait', cors: false,
    losing: `navigator.storage.getDirectory = async () => ({ getFileHandle() { ${TRAP}; } })` },
];

export async function watchesAPrint({ launch, serve, say, fail, out }) {
  const browser = await launch();
  for (const [at, { name, cors, losing }] of CASES.entries()) {
    const server = await serve(losing === undefined ? undefined : losingErrand(losing));
    const printer = await board({ cors });
    const origin = `http://127.0.0.1:${server.address().port}`;
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });
    try {
      await context.grantPermissions(['local-network-access'], { origin });
      const page = await context.newPage();
      const trap = [];
      page.on('pageerror', (error) => trap.push(error.message));
      page.on('console', (message) => {
        const text = message.text();
        if (/panicked at|RuntimeError|encrust thread:/.test(text)) trap.push(text);
      });
      await page.addInitScript(rememberPrinter, profile());
      await page.goto(`${origin}/`, { waitUntil: 'load', timeout: 60_000 });
      const followed = await follows(page, printer.asked, losing === undefined);
      const notice = await page.locator('#notice').innerText({ timeout: 1_000 }).catch(() => '');
      await page.screenshot({ path: join(out, `print-${at}.png`) }).catch(() => {});
      if (notice.trim()) fail(`${name}: the page says: ${notice.trim()}`);
      else if (!followed) fail(`${name}: the window stopped following it, ${JSON.stringify(printer.asked)}`);
      else if (losing === undefined && trap.length) fail(`${name}: ${trap[0].split('\n')[0]}`);
      else if (losing !== undefined && trap.filter((line) => line.includes(`apart: ${PICTURE}`)).length !== 1) {
        fail(`${name}: its thread was not lost once, as one apart, ${JSON.stringify(trap)}`);
      }
      else say(`the window follows ${name}`);
    } finally {
      await context.close();
      await printer.close();
      server.close();
    }
  }
  await browser.close();
}

async function follows(page, asked, pictured) {
  const until = Date.now() + WAIT_MS;
  let from;
  while (Date.now() < until) {
    await page.waitForTimeout(500);
    if (from === undefined && (pictured ? asked.picture : asked.status) > 0) from = asked.status;
    if (from !== undefined && asked.status >= from + MORE) return true;
  }
  return false;
}

// The worker's script, made to run `how` as the picture's errand starts.
function losingErrand(how) {
  return (path, bytes) => {
    if (!path.endsWith('thread.js')) return bytes;
    const text = bytes.toString();
    const broken = text.replace(/(function tookTask\(apart\) \{[^;]*;)/,
      (took) => `${took} if (apart === ${PICTURE}) { ${how}; }`);
    if (broken === text) throw new Error('thread.js has no tookTask to break');
    return broken;
  };
}

function profile() {
  return `${readFileSync(PRINTER, 'utf8')}\n[[machines]]\naddress = "127.0.0.1"\n`;
}

function rememberPrinter(toml) {
  localStorage.setItem('encrust.profiles/printers/smoke.toml', toml);
  localStorage.setItem('encrust.preferences', JSON.stringify({ printer: 'smoke', resin: null }));
}
