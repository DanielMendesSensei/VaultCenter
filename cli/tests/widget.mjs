// Run with node cli/tests/widget.mjs. No network, user projects, or system vault.
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { chromium } from 'playwright'

const html = await readFile(new URL('../src/mcp/review.html', import.meta.url), 'utf8')
const start = html.indexOf('const strings = ') + 'const strings = '.length
const strings = Function('"use strict"; return (' + html.slice(start, html.indexOf('\n  };\n', start) + 4) + ')')()
const browser = await chromium.launch({ executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH })
const receipt = { id: '11111111-1111-4111-8111-111111111111', status: 'pending', expires: Math.floor(Date.now() / 1000) + 900 }
const errors = []

async function testCard(bridge, width, theme, locale, code, dir = 'ltr') {
  const t = strings[code]
  assert(t, 'review.html has no strings for ' + code)
  const page = await browser.newPage({ offline: true, viewport: { width, height: 700 }, locale })
  page.on('pageerror', err => errors.push(err.message))
  page.on('request', () => errors.push('Unexpected network access'))
  page.on('console', msg => { if (msg.type() === 'error') errors.push(msg.text()) })
  page.setDefaultTimeout(4000)
  if (bridge === 'mcp') {
    await page.evaluate(({ html, receipt, theme, locale }) => {
      window.calls = []
      const iframe = document.createElement('iframe')
      iframe.style.cssText = 'border:0;width:100%;height:600px'
      iframe.setAttribute('sandbox', 'allow-scripts')
      window.addEventListener('message', event => {
        const message = event.data
        const send = payload => iframe.contentWindow.postMessage({ jsonrpc: '2.0', ...payload }, '*')
        if (message.method === 'ui/initialize') {
          send({ id: message.id, result: { protocolVersion: '2026-01-26', hostContext: { locale, theme }, hostCapabilities: {}, hostInfo: { name: 'fixture', version: '1' } } })
        } else if (message.method === 'ui/notifications/initialized') {
          send({ method: 'ui/notifications/tool-result', params: { structuredContent: receipt } })
        } else if (message.method === 'tools/call') {
          window.calls.push(message.params)
          const payload = message.params.name === 'vaultcenter_review' ? receipt : { ...receipt, status: 'approved', count: 7, bindings: { SECRET_NAME: '/local/not-for-this-ui' } }
          send({ id: message.id, result: { structuredContent: payload } })
        }
      })
      document.body.append(iframe)
      iframe.srcdoc = html
    }, { html, receipt, theme, locale })
  } else {
    await page.evaluate(({ receipt, theme, locale }) => {
      window.calls = []
      window.openai = {
        theme, locale, toolOutput: receipt,
        async callTool(name, args) {
          window.calls.push({ name, arguments: args })
          return { structuredContent: name === 'vaultcenter_review' ? receipt : { ...receipt, status: 'approved', count: 7 } }
        },
      }
    }, { receipt, theme, locale })
    await page.setContent(html)
  }
  const card = bridge === 'mcp' ? page.frameLocator('iframe') : page
  await card.locator('#review').waitFor()
  assert.equal(await card.locator('html').getAttribute('data-theme'), theme)
  assert.equal(await card.locator('html').getAttribute('lang'), code)
  assert.equal(await card.locator('html').getAttribute('dir'), dir)
  assert.equal(await card.locator('#caption').textContent(), t.action)
  assert.equal(await card.locator('#heading').textContent(), t.pending)
  assert.match(await card.locator('#expiry').textContent(), /\d/)
  assert.equal(await card.locator('html').evaluate(el => el.scrollWidth <= el.clientWidth), true)
  assert.equal(await card.locator('input,textarea,form,a').count(), 0)
  assert.equal(await page.evaluate(() => window.calls.length), 0)
  await card.locator('#review').click()
  await card.locator('#refresh').click()
  await card.locator('[data-state=approved]').waitFor()
  assert.deepEqual(await page.evaluate(() => window.calls), [
    { name: 'vaultcenter_review', arguments: { id: receipt.id } },
    { name: 'vaultcenter_review_status', arguments: { id: receipt.id } },
  ])
  assert.equal(await card.locator('#hint').textContent(), t.many.replace('{count}', '7'))
  assert.equal(await card.locator('#heading').textContent(), t.approved)
  assert.doesNotMatch(await card.locator('body').innerText(), /SECRET_NAME|not-for-this-ui/)
  assert.equal(await card.locator('#review').isVisible(), false)
  await page.close()
}

try {
  await testCard('mcp', 620, 'light', 'pt-BR', 'pt-BR')
  await testCard('mcp', 320, 'dark', 'en-US', 'en')
  await testCard('openai', 390, 'dark', 'pt-BR', 'pt-BR')
  // Same matching as the desktop app (src/i18n.ts): region falls back to the
  // language, the script picks among varieties, and unknown languages get English.
  await testCard('mcp', 390, 'light', 'de-DE', 'de')
  await testCard('mcp', 320, 'dark', 'ar-EG', 'ar', 'rtl')
  await testCard('openai', 390, 'light', 'zh-CN', 'zh-Hans')
  await testCard('mcp', 390, 'light', 'pnb-PK', 'pnb', 'rtl')
  await testCard('mcp', 390, 'dark', 'nl-NL', 'en')
  assert.deepEqual(errors, [])
  console.log('MCP Apps and OpenAI bridge fixtures passed offline.')
} finally {
  await browser.close()
}
