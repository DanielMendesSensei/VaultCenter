import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFileSync, readdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const read = file => JSON.parse(readFileSync(new URL(file, import.meta.url), 'utf8'))
const ui = '../src/locales/'
const languages = read(ui + 'languages.json')
const codes = new Set(languages.map(language => language.code))
assert.equal(languages.length, 50)
assert.equal(codes.size, 50)
assert(codes.has('pt-BR') && codes.has('en'))
const astKeys = JSON.parse(execFileSync(process.execPath, [fileURLToPath(new URL('collect-i18n.mjs', import.meta.url))], {encoding: 'utf8'}))
const expectedFiles = [...codes].filter(code => code !== 'pt-BR').map(code => code + '.json').sort()
const slots = text => (text.match(/\{[a-zA-Z0-9_]+\}/g) ?? []).sort()
const technical = text => (text.match(/VAULTCENTER_HOME|VaultCenter|\.env(?![a-z])|AWS|KMS|MCP|MIT|SSM|UTF-8/g) ?? []).sort()
for (const {code,name,rtl} of languages) {
  assert.match(code, /^[a-z]{2,3}(?:-[A-Za-z]{2,4})?$/)
  assert(name.trim() && typeof rtl === 'boolean')
  assert.equal(rtl, ['ar','ur','arz','pnb','fa','apc','apd','arq','ary'].includes(code), code)
}

for (const dir of [ui, '../src/native-locales/']) {
  const en = read(dir + 'en.json')
  const keys = Object.keys(en).sort()
  if (dir === ui) assert.deepEqual(keys, astKeys, 'Refresh UI keys with node scripts/collect-i18n.mjs')
  const files = readdirSync(new URL(dir, import.meta.url)).filter(name => name !== 'languages.json').sort()
  assert.deepEqual(files, expectedFiles, dir)
  for (const file of files) {
    const texts = read(dir + file)
    const label = dir + file
    assert.deepEqual(Object.keys(texts).sort(), keys, label)
    for (const key of keys) {
      const text = texts[key]
      const where = label + ' → ' + key
      assert(typeof text === 'string' && text.trim(), where)
      assert.doesNotMatch(text, /[\u0000-\u0008\u000B\u000C\u000E-\u001F\u202A-\u202E\u2066-\u2069\uFFFD]|ZX\s*\d+\s*Q/i, where)
      assert.deepEqual(slots(text), slots(key), where)
      assert.doesNotMatch(text.replace(/\{[a-zA-Z0-9_]+\}/g, ''), /[{}]/, where)
      assert.deepEqual(technical(text), technical(en[key]), where)
    }
    if (file !== 'en.json') {
      // Nigerian Pidgin shares many short labels with English. Check the
      // longer messages in every language, where copying is unambiguous.
      const phrases = keys.filter(key => en[key].length > 30)
      const different = phrases.filter(key => texts[key] !== en[key])
      assert(different.length > phrases.length * 0.95, label + ' has too much untranslated text')
    }
    const choices = dir === ui ? ['Aprovar pedido','Recusar pedido','Cancelar'] : ['Confirmar','Cancelar']
    assert.equal(new Set(choices.map(key => texts[key].trim().toLowerCase())).size, choices.length, label)
  }
  console.log(dir, keys.length, 'messages in', codes.size, 'languages including pt-BR')
}

// The MCP App card runs inside the AI client and cannot load the catalogs, so
// review.html carries its own strings. Keep them in step with the app.
const card = readFileSync(new URL('../cli/src/mcp/review.html', import.meta.url), 'utf8')
const cardStart = card.indexOf('const strings = ') + 'const strings = '.length
const cardStrings = Function('"use strict"; return (' + card.slice(cardStart, card.indexOf('\n  };\n', cardStart) + 4) + ')')()
assert.deepEqual(Object.keys(cardStrings).sort(), [...codes].sort(), 'review.html needs strings for every app language')
const cardRtl = card.match(/const rtl = new Set\((\[[^\]]*\])\)/)
assert(cardRtl, 'review.html needs the right-to-left languages')
assert.deepEqual(JSON.parse(cardRtl[1]).sort(), languages.filter(item => item.rtl).map(item => item.code).sort(), 'review.html right-to-left languages')
const cardEn = cardStrings.en
const cardKeys = Object.keys(cardEn).sort()
for (const code of codes) {
  const texts = cardStrings[code]
  const label = 'review.html → ' + code
  const catalog = code === 'pt-BR' ? null : read(ui + code + '.json')
  const screen = key => catalog ? catalog[key] : key
  assert.deepEqual(Object.keys(texts).sort(), cardKeys, label)
  for (const key of cardKeys) {
    const text = texts[key]
    const where = label + ' → ' + key
    assert(typeof text === 'string' && text.trim(), where)
    assert.doesNotMatch(text, /[\u0000-\u001F‪-‮⁦-⁩�"<>]/, where)
    assert.deepEqual(slots(text), slots(cardEn[key]), where)
    assert.doesNotMatch(text.replace(/\{[a-zA-Z0-9_]+\}/g, ''), /[{}]/, where)
    assert.deepEqual(technical(text), technical(cardEn[key]), where)
  }
  assert(texts.fallback.includes(screen('Pedidos da IA')), label + ' → fallback must name the AI requests screen as the app does')
  const buttons = ['action', 'again', 'wait', 'sync', 'checking']
  assert.equal(new Set(buttons.map(key => texts[key].trim().toLowerCase())).size, buttons.length, label + ' → button labels')
  if (code !== 'en') {
    const phrases = cardKeys.filter(key => cardEn[key].length > 30)
    assert.deepEqual(phrases.filter(key => texts[key] === cardEn[key]), [], label + ' has untranslated text')
  }
}
console.log('review.html', cardKeys.length, 'messages in', codes.size, 'languages including pt-BR')
