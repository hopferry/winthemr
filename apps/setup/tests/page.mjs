// Works the setup page like a person: node page.mjs click "Install" | see "You're all set."
const [, , action, text] = process.argv
const wait = (ms) => new Promise((r) => setTimeout(r, ms))
const find = `[...document.querySelectorAll(${action === 'click' ? "'button, label'" : "'h1, p'"})].find((e) => (e.getAttribute('aria-label') ?? e.innerText).trim().startsWith(${JSON.stringify(text)}) && !e.disabled)`

for (let i = 0; i < 100; i++) {
  await wait(200)
  try {
    const page = (await (await fetch('http://127.0.0.1:9222/json')).json()).find((t) => t.type === 'page')
    const socket = new WebSocket(page.webSocketDebuggerUrl)
    await new Promise((ok, no) => { socket.onopen = ok; socket.onerror = no })
    const answer = new Promise((ok) => { socket.onmessage = (m) => ok(JSON.parse(m.data)) })
    socket.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression: `(() => { const e = ${find}; ${action === 'click' ? 'e?.click();' : ''} return !!e })()` } }))
    const done = (await answer).result?.result?.value
    socket.close()
    if (done) process.exit(0)
  } catch { /* the page isn't up yet */ }
}
console.error(`Couldn't ${action} "${text}"`)
process.exit(1)
