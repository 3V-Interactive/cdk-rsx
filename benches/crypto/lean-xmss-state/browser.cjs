// Local automated benchmark. Synthetic same-origin tabs, isolated profile,
// all page requests intercepted in-process. No server or network dependency.
const assert = require("node:assert/strict");
const { createHash } = require("node:crypto");
const { readFileSync } = require("node:fs");
const { chromium } = require("playwright");

function worker() {
  onmessage = async ({ data: { scope, scenario, fresh } }) => {
    try {
      const dir = await navigator.storage.getDirectory();
      const handles = [];
      const result = {};
      let api;
      const view = (p, n) => new Uint8Array(api.memory.buffer, p, n);
      const fixture = {
        clock: () => performance.now(),
        length: file => handles[file].getSize(),
        read: (file, p, n) => handles[file].read(view(p, n), { at: 0 }),
        persist(file, p, n) {
          const handle = handles[file];
          const size = handle.write(view(p, n), { at: file ? handle.getSize() : 0 });
          handle.flush();
          return size;
        },
        print(p, n) { result.profile = new TextDecoder().decode(view(p, n)); },
      };
      const module = await WebAssembly.instantiateStreaming(fetch("/fixture.wasm"), { fixture });
      api = module.instance.exports;
      // Web Locks spans both flushes per transition, including signing.
      const pending = navigator.locks.request(scope, async () => {
        try {
          for (const suffix of ["witness", "log"]) {
            const name = scope + "-" + suffix;
            if (fresh) {
              try {
                await dir.getFileHandle(name);
                throw Error("not fresh");
              } catch (e) {
                if (e.name !== "NotFoundError") throw e;
              }
            }
            const file = await dir.getFileHandle(name, { create: fresh });
            handles.push(await file.createSyncAccessHandle());
          }
          if (scope === "race") {
            result.code = api.contention(scenario);
            const bytes = new Uint8Array(handles[1].getSize());
            if (handles[1].read(bytes, { at: 0 }) !== bytes.length) throw Error("short log");
            result.log = Array.from(bytes);
          } else {
            api.measure(scenario);
            result.capacity = api.memory.buffer.byteLength;
          }
        } finally {
          for (const h of handles) h.close();
        }
      });
      postMessage("queued");
      await pending;
      postMessage(result);
    } catch (e) {
      postMessage({ error: String(e) + "\n" + e.stack });
    }
  };
}

async function run() {
  const wasm = readFileSync(process.argv[2]);
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM || "chromium",
    chromiumSandbox: true, args: ["--disable-background-networking", "--disable-gpu"],
  });
  try {
    console.log("Chromium", browser.version(), "wasm_bytes", wasm.length,
      "sha256", createHash("sha256").update(wasm).digest("hex"));
    const context = await browser.newContext({ serviceWorkers: "block" });
    await context.route("**/*", route => {
      const { origin, pathname } = new URL(route.request().url());
      if (origin !== "https://xmss.invalid") return route.abort();
      const resources = {
        "/": ["text/html", "<!doctype html><title>XMSS test</title>"],
        "/worker.js": ["text/javascript", "(" + worker.toString() + ")()"],
        "/fixture.wasm": ["application/wasm", wasm],
      };
      if (!Object.hasOwn(resources, pathname)) return route.abort();
      const [contentType, body] = resources[pathname];
      return route.fulfill({ contentType, body, headers: {
        "Cross-Origin-Opener-Policy": "same-origin",
        "Cross-Origin-Embedder-Policy": "require-corp",
      } });
    });
    const pages = await Promise.all([context.newPage(), context.newPage()]);
    for (const page of pages) await page.goto("https://xmss.invalid/");
    const call = (page, scope, scenario, fresh = false) =>
      page.evaluate(data => new Promise((resolve, reject) => {
        const w = new Worker("/worker.js");
        w.onerror = e => reject(Error(e.message));
        w.onmessage = ({ data }) => {
          if (data === "queued") return;
          w.terminate();
          if (data.error) reject(Error(data.error));
          else resolve(data);
        };
        w.postMessage(data);
      }), { scope, scenario, fresh });
    const [a, b] = pages;
    const initial = await call(a, "race", 0, true);
    assert.equal(initial.code, 0);
    // Keep an independent barrier until two tabs actually queue on the lock.
    await a.evaluate(() => new Promise(ready => {
      navigator.locks.request("race", () => new Promise(release => {
        window.release = release;
        ready();
      }));
    }));
    const race = Promise.all(pages.map(page => call(page, "race", 1)));
    await a.waitForFunction(async () =>
      (await navigator.locks.query()).pending.filter(l => l.name === "race").length === 2);
    await a.evaluate(() => window.release());
    const pair = await race;
    assert.deepEqual(pair.map(r => r.code).sort(), [10, 20]);
    assert.deepEqual(pair[0].log, pair[1].log);
    const later = await Promise.all([call(a, "race", 2), call(b, "race", 3)]);
    assert.deepEqual(later.map(r => r.code), [30, 11]);
    assert.equal((await call(a, "race", 4)).code, 31);
    await b.reload();
    const replay = await call(b, "race", 3);
    assert.equal(replay.code, 21);
    assert.deepEqual(replay.log, later[1].log);
    await a.evaluate(async bytes => {
      const root = await navigator.storage.getDirectory();
      const writer = await (await root.getFileHandle("race-log")).createWritable();
      await writer.write(Uint8Array.from(bytes));
      await writer.close();
    }, initial.log);
    assert.equal((await call(b, "race", 1)).code, 40);
    console.log("PASS two tabs, exact replay, conflict, exhaustion boundary, reload, stale backup");
    for (const scenario of [0, 1, 2, 3]) {
      const r = await call(a, "profile" + scenario, scenario, true);
      assert.ok(r.profile);
      console.log(r.profile, "wasm_capacity=" + r.capacity);
    }
  } finally {
    await browser.close();
  }
}

run().catch(e => { console.error(e); process.exitCode = 1; });
