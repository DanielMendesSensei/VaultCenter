import { readdirSync, readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { join } from 'node:path'
import ts from 'typescript'

// Only catalog static UI text. Vault data belongs in interpolation arguments.
const messages = new Set()
function walk(dir) {
  for (const entry of readdirSync(dir, {withFileTypes: true})) {
    const path = join(dir, entry.name)
    if (entry.isDirectory()) { walk(path); continue }
    if (!/\.tsx?$/.test(entry.name)) continue
    const file = ts.createSourceFile(path, readFileSync(path, 'utf8'), ts.ScriptTarget.Latest, true)
    function visit(node) {
      if (ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === 't') {
        const [key] = node.arguments
        if (!key || !ts.isStringLiteralLike(key) || !key.text.trim()) {
          const {line} = file.getLineAndCharacterOfPosition(node.getStart(file))
          throw new Error(`${path}:${line + 1} requires a static translation key`)
        }
        messages.add(key.text)
      }
      ts.forEachChild(node, visit)
    }
    visit(file)
  }
}
walk(fileURLToPath(new URL('../src/', import.meta.url)))
console.log(JSON.stringify([...messages].sort(), null, 2))
