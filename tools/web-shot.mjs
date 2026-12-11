#!/usr/bin/env node
// The browser build as a browser shows it, with no window: starts a headless Chrome (or with
// `--firefox` a Firefox) of its own — a throwaway profile, never the one you browse with — opens
// `url`, waits, and saves a picture of the page. The page's console is printed; the exit status is 1
// if it logged an error or threw. What `phone_shot` is for the phone, for `tools/web-build.sh
// serve`'s page.
//
//   node tools/web-shot.mjs <url> <out.png> [--firefox] [--wait seconds] [--size W H] [--scale S]
//       [--touch] [--throttle MB/s] [--tap X Y | --click X Y]... [--after seconds] [--eval expression]
//
// `--size` is in CSS pixels and `--scale` their density (a phone held sideways: `--size 873 393
// --scale 2.75 --touch`). After the wait, each `--tap` (a finger) or `--click` (the mouse's left
// button) at CSS pixels, in order, a second apart; then `--after` seconds more before the picture.
// `--eval` prints what a JavaScript expression in the page gives then (a promise is awaited).
// `--throttle` (Chrome) downloads at that many megabytes a second, to see the page load.
//
// Chrome is `$CHROME`, else `google-chrome-stable`, driven through the DevTools protocol; Firefox is
// `$FIREFOX`, else `firefox`, driven through WebDriver BiDi. WebGPU is turned on for both — Firefox
// on Linux has it behind a preference.

import { spawn } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const args = process.argv.slice(2);
const [url, out] = args;
if (!url || !out || url.startsWith("--")) {
  console.error("usage: web-shot.mjs <url> <out.png> [--firefox] [--wait s] [--size W H] [--scale S] [--touch] [--tap X Y | --click X Y]... [--after s] [--eval js]");
  process.exit(2);
}
const after = (flag, n) => {
  const i = args.indexOf(flag);
  return i < 0 ? null : args.slice(i + 1, i + 1 + n).map(Number);
};
const wait = (after("--wait", 1) ?? [20])[0];
const [width, height] = after("--size", 2) ?? [1280, 720];
const scale = (after("--scale", 1) ?? [1])[0];
const touch = args.includes("--touch");
const actions = args.flatMap((a, i) => (a === "--tap" || a === "--click" ? [[a, Number(args[i + 1]), Number(args[i + 2])]] : []));
const settle = (after("--after", 1) ?? [1])[0];
const expression = args.includes("--eval") ? args[args.indexOf("--eval") + 1] : null;
const throttle = after("--throttle", 1)?.[0];
const sleep = (s) => new Promise((resolve) => setTimeout(resolve, s * 1000));

let failed = false;
/// A line of the page's console, printed; an error fails the run.
const consoleLine = (level, text) => {
  // The engine's tracing lines carry `%c` styling; the text is what is left.
  console.log(`[${level}] ${text.replace(/%c/g, "").split("color:")[0].trim()}`);
  if (level === "error" || level === "exception") failed = true;
};

/// A browser of its own, its profile thrown away after: `program` with `flags`, its protocol's
/// address read from what it prints.
async function launch(program, flags, listening, setUp) {
  const profile = mkdtempSync(join(tmpdir(), "web-shot-"));
  setUp?.(profile);
  const child = spawn(program, flags(profile), { stdio: ["ignore", "pipe", "pipe"] });
  const endpoint = await new Promise((resolve, reject) => {
    let text = "";
    const read = (chunk) => {
      text += chunk;
      const found = text.match(listening);
      if (found) resolve(found[1]);
    };
    child.stdout.on("data", read);
    child.stderr.on("data", read);
    child.on("exit", () => reject(new Error(`${program} exited: ${text.slice(-500)}`)));
  });
  const close = () => {
    child.kill();
    return sleep(0.5).then(() => rmSync(profile, { recursive: true, force: true }));
  };
  return { endpoint, close };
}

/// A JSON-over-WebSocket connection: `call(message)` sends it with an id and resolves with the
/// reply to it; everything else goes to `onEvent`.
async function connect(endpoint, isReply, onEvent) {
  const socket = new WebSocket(endpoint);
  await new Promise((resolve, reject) => {
    socket.addEventListener("open", resolve);
    socket.addEventListener("error", () => reject(new Error(`no connection to ${endpoint}`)));
  });
  let next = 0;
  const pending = new Map();
  socket.addEventListener("message", ({ data }) => {
    const message = JSON.parse(data);
    const reply = message.id !== undefined && pending.get(message.id);
    if (!reply) return onEvent(message);
    pending.delete(message.id);
    const error = isReply(message);
    if (error) reply.reject(new Error(error));
    else reply.resolve(message.result);
  });
  return (message) => new Promise((resolve, reject) => {
    const id = ++next;
    pending.set(id, { resolve, reject });
    socket.send(JSON.stringify({ id, ...message }));
  });
}

async function chrome() {
  const { endpoint, close } = await launch(process.env.CHROME ?? "google-chrome-stable", (profile) => [
    "--headless=new",
    `--user-data-dir=${profile}`,
    "--no-first-run",
    // (a match has its music: not out of this computer's speakers)
    "--mute-audio",
    "--remote-debugging-port=0",
    "--enable-unsafe-webgpu",
    "--enable-features=Vulkan",
    "--use-angle=vulkan",
    `--window-size=${width},${height}`,
    // The density as the browser's own, not DevTools' emulation of it: emulated, `devicePixelRatio`
    // says 2.75 while the canvas's device-pixel box stays at CSS pixels — which no phone does, and
    // which made the engine read a phone's frame as one 2.75 times smaller than it was.
    `--force-device-scale-factor=${scale}`,
    "about:blank",
  ], /DevTools listening on (ws:\/\/\S+)/);
  let session = null;
  const call = await connect(endpoint, (m) => m.error?.message, (message) => {
    if (message.method === "Runtime.consoleAPICalled") {
      consoleLine(message.params.type, message.params.args.map((a) => a.value ?? a.description ?? "").join(" "));
    } else if (message.method === "Runtime.exceptionThrown") {
      const details = message.params.exceptionDetails;
      consoleLine("exception", details.exception?.description ?? details.text);
    }
  });
  const send = (method, params = {}) => call({ method, params, ...(session ? { sessionId: session } : {}) });
  const { targetId } = await send("Target.createTarget", { url: "about:blank" });
  ({ sessionId: session } = await send("Target.attachToTarget", { targetId, flatten: true }));
  await send("Runtime.enable");
  await send("Page.enable");
  await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 0, mobile: touch });
  if (touch) await send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
  if (throttle) {
    await send("Network.enable");
    const bytes = throttle * 1048576;
    await send("Network.emulateNetworkConditions", { offline: false, latency: 50, downloadThroughput: bytes, uploadThroughput: bytes });
  }
  return {
    close,
    navigate: (to) => send("Page.navigate", { url: to }),
    async tap(x, y) {
      await send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
      await sleep(0.1);
      await send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    },
    async click(x, y) {
      await send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
      await send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", buttons: 1, clickCount: 1 });
      await sleep(0.1);
      await send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button: "left", buttons: 0, clickCount: 1 });
    },
    async evaluate(js) {
      const value = await send("Runtime.evaluate", { expression: js, returnByValue: true, awaitPromise: true });
      return value.result.value ?? value.exceptionDetails?.text;
    },
    screenshot: async () => (await send("Page.captureScreenshot", { format: "png" })).data,
  };
}

/// A WebDriver BiDi remote value as the plain value it stands for (the DevTools protocol's
/// `returnByValue` gives that already).
function plain(remote) {
  if (!remote || typeof remote !== "object") return remote;
  switch (remote.type) {
    case "array": return remote.value.map(plain);
    case "object": return Object.fromEntries(remote.value.map(([k, v]) => [typeof k === "string" ? k : plain(k), plain(v)]));
    case "undefined": case "null": return null;
    default: return remote.value;
  }
}

async function firefox() {
  const port = 9300 + Math.floor(Math.random() * 600);
  const { endpoint, close } = await launch(process.env.FIREFOX ?? "firefox", (profile) => [
    "--headless",
    "--no-remote",
    "--profile", profile,
    `--remote-debugging-port=${port}`,
    "about:blank",
  ], /WebDriver BiDi listening on (ws:\/\/\S+)/, (profile) => writeFileSync(join(profile, "user.js"), [
    'user_pref("dom.webgpu.enabled", true);',
    'user_pref("gfx.webgpu.ignore-blocklist", true);',
    `user_pref("layout.css.devPixelsPerPx", "${scale}");`,
  ].join("\n")));
  const call = await connect(`${endpoint}/session`, (m) => m.type === "error" && `${m.error}: ${m.message}`, (message) => {
    if (message.method === "log.entryAdded") {
      const entry = message.params;
      consoleLine(entry.type === "javascript" ? "exception" : entry.level, entry.text ?? "");
    }
  });
  const send = (method, params = {}) => call({ method, params });
  await send("session.new", { capabilities: {} });
  await send("session.subscribe", { events: ["log.entryAdded"] });
  const { contexts } = await send("browsingContext.getTree", {});
  const context = contexts[0].context;
  await send("browsingContext.setViewport", { context, viewport: { width, height } });
  const pointer = (type, x, y) => send("input.performActions", {
    context,
    actions: [{
      type: "pointer",
      id: type,
      parameters: { pointerType: type },
      actions: [
        { type: "pointerMove", x: Math.round(x), y: Math.round(y) },
        { type: "pointerDown", button: 0 },
        { type: "pause", duration: 100 },
        { type: "pointerUp", button: 0 },
      ],
    }],
  });
  return {
    async close() {
      await send("session.end").catch(() => {});
      await close();
    },
    navigate: (to) => send("browsingContext.navigate", { context, url: to, wait: "none" }),
    tap: (x, y) => pointer("touch", x, y),
    click: (x, y) => pointer("mouse", x, y),
    async evaluate(js) {
      const value = await send("script.evaluate", { expression: js, target: { context }, awaitPromise: true, resultOwnership: "none" });
      return value.type === "success" ? plain(value.result) : value.exceptionDetails?.text;
    },
    screenshot: async () => (await send("browsingContext.captureScreenshot", { context })).data,
  };
}

const watchdog = setTimeout(() => {
  console.error("web-shot: the browser did not answer");
  process.exit(1);
}, (wait + settle + 90 + actions.length) * 1000);

const browser = args.includes("--firefox") ? await firefox() : await chrome();
await browser.navigate(url);
await sleep(wait);
for (const [kind, x, y] of actions) {
  await (kind === "--tap" ? browser.tap(x, y) : browser.click(x, y));
  await sleep(1);
}
await sleep(settle);
console.log(`web-shot: ${await browser.evaluate("(() => { const c = document.querySelector('canvas'); return c ? `canvas ${c.width}×${c.height} drawn, ${c.clientWidth}×${c.clientHeight} shown` : 'no canvas'; })()")}`);
if (expression) console.log(`web-shot: ${expression} → ${JSON.stringify(await browser.evaluate(expression))}`);
writeFileSync(out, Buffer.from(await browser.screenshot(), "base64"));
console.log(`web-shot: ${out}`);
await browser.close();
clearTimeout(watchdog);
process.exit(failed ? 1 : 0);
