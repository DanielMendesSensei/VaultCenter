// Checks translated documentation folders against the pt-BR source.
// LOCALES="es it" node --test docs-site/tools/translations.test.mjs
// Without LOCALES it checks every folder in docs-site/docs except pt-BR and assets.
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { existsSync, readdirSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const tools = dirname(fileURLToPath(import.meta.url))
const docs = join(tools, '..', 'docs')
const requested = (process.env.LOCALES ?? '').split(/\s+/).filter(Boolean)
const locales = requested.length ? requested : readdirSync(docs, { withFileTypes: true })
  .filter(entry => entry.isDirectory() && !['pt-BR', 'assets'].includes(entry.name))
  .map(entry => entry.name)

for (const locale of locales) {
  test(`docs-site/docs/${locale} matches the pt-BR source`, () => {
    assert.ok(existsSync(join(docs, locale)), `docs-site/docs/${locale} does not exist`)
    const run = spawnSync('python3', [join(tools, 'check_translation.py'), locale], { encoding: 'utf8' })
    assert.equal(run.error, undefined, String(run.error))
    assert.equal(run.status, 0, run.stdout + run.stderr)
    assert.match(run.stdout, new RegExp(`^${locale}: OK$`, 'm'))
  })
}
