#!/usr/bin/env node
// Screenshots of the panel in the mock host (mock-host.mjs), from headless Google Chrome driven over the
// DevTools protocol (Node's built-in WebSocket; no npm packages). Never the real clipboard, never a window
// on screen.
//
//   node integrations/codex/dev/shoot.mjs --url 'http://127.0.0.1:8790/?open=工作/周报' --out /tmp/shots [--steps steps.json] [--size 1280x860] [--lang zh-CN]
//
// --record out.mp4 also films the run (needs ffmpeg).
//
// Steps (a JSON array; coordinates are in the panel's iframe, CSS px):
//   {"wait": 800}                      ms
//   {"ready": 30000}                   until the app has drawn (its canvas is up and #status is empty), then 1.5 s
//   {"click": [x, y]}  {"dbl": [x, y]} {"drag": [x1, y1, x2, y2], "mods": ["Meta"]}
//   {"type": "text"}                   inserted as typed text (IME-style insertText)
//   {"key": "Enter"}                   also "Escape", "Backspace", "Tab", "ArrowDown"…; {"key": "a", "mods": ["Meta"]}
//   {"open": "工作/周报"}              the host sends a tool-result naming it
//   {"eval": "js"}                     in the host page; its value is printed
//   {"shot": "name"}                   <out>/name.png, and name.jpg (sips, 1000 px wide) beside it
// Without --steps: ready, shot "panel". The host's /log is written to <out>/log.json at the end.

import { spawn, execFileSync } from 'node:child_process'
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const arg = (k, d) => { const i = process.argv.indexOf(k); return i > 0 ? process.argv[i + 1] : d }
const url = arg('--url', 'http://127.0.0.1:8790/')
const out = arg('--out', join(tmpdir(), 'quiet-panel-shots'))
const [W, H] = arg('--size', '1280x860').split('x').map(Number)
const steps = arg('--steps') ? JSON.parse(readFileSync(arg('--steps'), 'utf8')) : [{ ready: 60000 }, { shot: 'panel' }]
const CHROME = process.env.CHROME || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
const port = 9300 + Math.floor(Math.random() * 500)
mkdirSync(out, { recursive: true })
const profile = mkdtempSync(join(tmpdir(), 'quiet-shoot-'))
const lang = arg('--lang')
const chrome = spawn(CHROME, [...(lang ? [`--lang=${lang}`, `--accept-lang=${lang}`] : []), '--headless=new', '--enable-unsafe-webgpu', '--use-angle=metal', `--remote-debugging-port=${port}`, `--user-data-dir=${profile}`,
  '--no-first-run', '--no-default-browser-check', '--disable-extensions', '--hide-scrollbars', `--window-size=${W},${H}`, 'about:blank'], { stdio: 'ignore' })
const done = (code) => { try { chrome.kill() } catch {} try { rmSync(profile, { recursive: true, force: true }) } catch {} process.exit(code) }
const sleep = (ms) => new Promise((ok) => setTimeout(ok, ms))

let target
for (let i = 0; i < 100 && !target; i++) {
  await sleep(100)
  try { target = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((t) => t.type === 'page') } catch {}
}
if (!target) { console.error('Chrome did not start'); done(1) }
const ws = new WebSocket(target.webSocketDebuggerUrl)
await new Promise((ok, no) => { ws.onopen = ok; ws.onerror = no })
let seq = 0; const pending = new Map()
// --record <file.mp4>: the page as it changes (CDP screencast frames, timed, joined by ffmpeg)
const record = arg('--record'), frames = []
ws.onmessage = (ev) => { const m = JSON.parse(ev.data); if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id) } else if (m.method === 'Page.screencastFrame') { frames.push({ t: m.params.metadata.timestamp, data: m.params.data }); ws.send(JSON.stringify({ id: ++seq, method: 'Page.screencastFrameAck', params: { sessionId: m.params.sessionId } })) } else if (m.method === 'Runtime.exceptionThrown') console.error('exception:', m.params.exceptionDetails?.exception?.description?.slice(0, 300)) }
const cdp = (method, params = {}) => new Promise((ok, no) => { const id = ++seq; pending.set(id, (m) => m.error ? no(new Error(method + ': ' + m.error.message)) : ok(m.result)); ws.send(JSON.stringify({ id, method, params })) })
const evaluate = async (expression) => (await cdp('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })).result?.value

await cdp('Page.enable'); await cdp('Runtime.enable')
// A headless page never has the system's focus: without this the app draws as an inactive window (no caret, no selection).
await cdp('Emulation.setFocusEmulationEnabled', { enabled: true })
await cdp('Emulation.setDeviceMetricsOverride', { width: W, height: H, deviceScaleFactor: Number(process.env.DSF || 1), mobile: false })
await cdp('Page.navigate', { url })
await sleep(500)

// Where the iframe is, to turn panel coordinates into page ones.
const frame = async () => evaluate(`(() => { const r = document.getElementById('f').getBoundingClientRect(); return [r.left, r.top] })()`)
// `buttons` too: the app reads pointer events, which take the held buttons from it.
const mouse = async (type, x, y, extra = {}) => cdp('Input.dispatchMouseEvent', { type, x, y, button: 'left', buttons: type === 'mousePressed' ? 1 : 0, clickCount: 1, pointerType: 'mouse', ...extra })
const KEYS = { Enter: [13, '\r'], Escape: [27, ''], Backspace: [8, ''], Tab: [9, '\t'], ArrowDown: [40, ''], ArrowUp: [38, ''], ArrowLeft: [37, ''], ArrowRight: [39, ''] }
const MODS = { Alt: 1, Control: 2, Meta: 4, Shift: 8 }

if (record) await cdp('Page.startScreencast', { format: 'jpeg', quality: 85, everyNthFrame: 1 })
for (const s of steps) {
  const [fx, fy] = await frame()
  if (s.wait) await sleep(s.wait)
  else if (s.ready) {
    const until = Date.now() + s.ready
    let up = false
    while (Date.now() < until && !(up = await evaluate(`(() => { const d = document.getElementById('f').contentDocument; return !!(d && d.querySelector('canvas') && !d.getElementById('status')?.textContent) })()`))) await sleep(300)
    if (!up) console.error('the app did not draw in time:', await evaluate(`document.getElementById('f').contentDocument?.getElementById('status')?.textContent`), await evaluate(`JSON.stringify(document.getElementById('f').contentWindow?.quietErrors || [])`))
    await sleep(1500)
  } else if (s.click || s.dbl) {
    const [x, y] = s.click || s.dbl
    await mouse('mouseMoved', fx + x, fy + y, { button: 'none' })
    for (let n = 1; n <= (s.dbl ? 2 : 1); n++) { await mouse('mousePressed', fx + x, fy + y, { clickCount: n }); await mouse('mouseReleased', fx + x, fy + y, { clickCount: n }) }
    await sleep(250)
  } else if (s.drag) {
    const [x1, y1, x2, y2] = s.drag, modifiers = (s.mods || []).reduce((a, m) => a | (MODS[m] || 0), 0)
    await mouse('mouseMoved', fx + x1, fy + y1, { button: 'none', modifiers }); await mouse('mousePressed', fx + x1, fy + y1, { modifiers })
    for (let i = 1; i <= 12; i++) { await mouse('mouseMoved', fx + x1 + (x2 - x1) * i / 12, fy + y1 + (y2 - y1) * i / 12, { buttons: 1, modifiers }); await sleep(16) }
    await mouse('mouseReleased', fx + x2, fy + y2, { modifiers }); await sleep(300)
  } else if (s.type !== undefined) { await cdp('Input.insertText', { text: s.type }); await sleep(150) }
  else if (s.key) {
    const [code, text] = KEYS[s.key] || [s.key.toUpperCase().charCodeAt(0), s.mods?.length ? '' : s.key]
    const modifiers = (s.mods || []).reduce((a, m) => a | (MODS[m] || 0), 0)
    await cdp('Input.dispatchKeyEvent', { type: text ? 'keyDown' : 'rawKeyDown', key: s.key, windowsVirtualKeyCode: code, text, modifiers })
    await cdp('Input.dispatchKeyEvent', { type: 'keyUp', key: s.key, windowsVirtualKeyCode: code, modifiers }); await sleep(200)
  } else if (s.open) { await evaluate(`window.hostOpen(${JSON.stringify(s.open)})`); await sleep(1200) }
  else if (s.eval) console.log(JSON.stringify(await evaluate(s.eval)))
  else if (s.shot) {
    const { data } = await cdp('Page.captureScreenshot', { format: 'png' })
    const png = join(out, s.shot + '.png'); writeFileSync(png, Buffer.from(data, 'base64'))
    try { execFileSync('sips', ['-s', 'format', 'jpeg', '-s', 'formatOptions', '70', '--resampleWidth', '1000', png, '--out', join(out, s.shot + '.jpg')], { stdio: 'ignore' }) } catch {}
    console.log(png)
  }
}
if (record && frames.length) {
  await cdp('Page.stopScreencast')
  // each frame held until the next one, as an ffconcat list (the last for a second)
  const dir = mkdtempSync(join(tmpdir(), 'quiet-rec-')), list = ['ffconcat version 1.0']
  frames.forEach((f, i) => { writeFileSync(join(dir, `${i}.jpg`), Buffer.from(f.data, 'base64')); list.push(`file ${i}.jpg`, `duration ${((frames[i + 1]?.t ?? f.t + 1) - f.t).toFixed(3)}`) })
  writeFileSync(join(dir, 'list.txt'), list.join('\n'))
  try { execFileSync('ffmpeg', ['-y', '-loglevel', 'error', '-f', 'concat', '-i', join(dir, 'list.txt'), '-vf', 'fps=30,scale=trunc(iw/2)*2:trunc(ih/2)*2', '-pix_fmt', 'yuv420p', record]); console.log(record) } catch (e) { console.error('ffmpeg:', e.message) }
  rmSync(dir, { recursive: true, force: true })
}
try { writeFileSync(join(out, 'log.json'), JSON.stringify(await (await fetch(new URL('/log', url))).json(), null, 1)) } catch (e) { console.error('log:', e.message) }
ws.close(); done(0)
