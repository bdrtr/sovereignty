#!/usr/bin/env node
// The browser build as a browser shows it, with no window: starts a headless Chrome of its own (a
// throwaway profile — never the one you browse with), opens `url`, waits, and saves a picture of
// the page. The page's console is printed; the exit status is 1 if it logged an error or threw.
// What `phone_shot` is for the phone, for `tools/web-build.sh serve`'s page.
//
//   node tools/web-shot.mjs <url> <out.png> [--wait seconds] [--size W H] [--scale S] [--touch]
//       [--tap X Y | --click X Y]... [--after seconds] [--eval expression]
//
// `--size` is in CSS pixels and `--scale` their density (a phone held sideways: `--size 873 393
// --scale 2.75 --touch`). After the wait, each `--tap` (a finger) or `--click` (the mouse's left
// button) at CSS pixels, in order, a second apart; then `--after` seconds more before the picture.
// `--eval` prints what a JavaScript expression in the page gives then (a promise is awaited).
// Chrome is `$CHROME`, else `google-chrome-stable` on PATH; WebGPU is turned on for it.

import { spawn } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const args = process.argv.slice(2);
const [url, out] = args;
if (!url || !out || url.startsWith("--")) {
  console.error("usage: web-shot.mjs <url> <out.png> [--wait s] [--size W H] [--scale S] [--touch] [--tap X Y]...");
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

const profile = mkdtempSync(join(tmpdir(), "web-shot-"));
const chrome = spawn(process.env.CHROME ?? "google-chrome-stable", [
  "--headless=new",
  `--user-data-dir=${profile}`,
  "--no-first-run",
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
], { stdio: ["ignore", "ignore", "pipe"] });

const done = (code) => {
  chrome.kill();
  setTimeout(() => {
    rmSync(profile, { recursive: true, force: true });
    process.exit(code);
  }, 300);
};
setTimeout(() => {
  console.error("web-shot: Chrome did not answer");
  done(1);
}, (wait + settle + 60 + actions.length) * 1000);

const endpoint = await new Promise((resolve, reject) => {
  let text = "";
  chrome.stderr.on("data", (chunk) => {
    text += chunk;
    const found = text.match(/DevTools listening on (ws:\/\/\S+)/);
    if (found) resolve(found[1]);
  });
  chrome.on("exit", () => reject(new Error("Chrome exited: " + text.slice(-500))));
});

const socket = new WebSocket(endpoint);
await new Promise((resolve) => socket.addEventListener("open", resolve));
let next = 0;
const pending = new Map();
let session = null;
let failed = false;
socket.addEventListener("message", ({ data }) => {
  const message = JSON.parse(data);
  if (message.id && pending.has(message.id)) {
    const { resolve, reject } = pending.get(message.id);
    pending.delete(message.id);
    if (message.error) reject(new Error(message.error.message));
    else resolve(message.result);
    return;
  }
  if (message.method === "Runtime.consoleAPICalled") {
    // The engine's tracing lines carry `%c` styling; the text is what is left.
    const text = message.params.args.map((a) => a.value ?? a.description ?? "").join(" ").replace(/%c/g, "").split("color:")[0];
    console.log(`[${message.params.type}] ${text.trim()}`);
    if (message.params.type === "error") failed = true;
  } else if (message.method === "Runtime.exceptionThrown") {
    const details = message.params.exceptionDetails;
    console.log(`[exception] ${details.exception?.description ?? details.text}`);
    failed = true;
  }
});
const send = (method, params = {}, inSession = true) => new Promise((resolve, reject) => {
  const id = ++next;
  pending.set(id, { resolve, reject });
  socket.send(JSON.stringify({ id, method, params, ...(inSession && session ? { sessionId: session } : {}) }));
});

const { targetId } = await send("Target.createTarget", { url: "about:blank" }, false);
({ sessionId: session } = await send("Target.attachToTarget", { targetId, flatten: true }, false));
await send("Runtime.enable");
await send("Page.enable");
await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 0, mobile: touch });
if (touch) await send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
await send("Page.navigate", { url });
const sleep = (s) => new Promise((resolve) => setTimeout(resolve, s * 1000));
await sleep(wait);
for (const [kind, x, y] of actions) {
  if (kind === "--tap") {
    await send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
    await sleep(0.1);
    await send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
  } else {
    await send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
    await send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", buttons: 1, clickCount: 1 });
    await sleep(0.1);
    await send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button: "left", buttons: 0, clickCount: 1 });
  }
  await sleep(1);
}
await sleep(settle);
const canvas = await send("Runtime.evaluate", {
  expression: "(() => { const c = document.querySelector('canvas'); return c ? `canvas ${c.width}×${c.height} drawn, ${c.clientWidth}×${c.clientHeight} shown` : 'no canvas'; })()",
  returnByValue: true,
});
console.log(`web-shot: ${canvas.result.value}`);
const expression = args.includes("--eval") ? args[args.indexOf("--eval") + 1] : null;
if (expression) {
  const value = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
  console.log(`web-shot: ${expression} → ${JSON.stringify(value.result.value ?? value.exceptionDetails?.text)}`);
}
const { data } = await send("Page.captureScreenshot", { format: "png" });
writeFileSync(out, Buffer.from(data, "base64"));
console.log(`web-shot: ${out}`);
done(failed ? 1 : 0);
