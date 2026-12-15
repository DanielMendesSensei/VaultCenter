import { t, currentLocale } from './i18n'
import { invoke } from '@tauri-apps/api/core'
import { useRef, useState } from 'react'

export type Workspace = {
  workspace: string
  local?: boolean
  kmsKeyId?: string
  profile: string
  region: string
  account: string
  prefix: string
  demo: boolean
}
export type Session = { locked: boolean; configured: boolean }
export type Key = { path: string; version: number; updated: number }
export type RotationRow = Key & {
  mode: 'remind' | 'generate'
  intervalDays: number
  warnDays: number
  expiresAt: number | null
  dueAt: number
  status: 'ok' | 'soon' | 'due' | 'expired' | 'blocked'
  enabled: boolean
  canGenerate: boolean
  provider?: 'openai' | null
  pendingRevocation?: boolean
  events: {
    time: number
    action: 'enabled' | 'disabled' | 'rotated' | 'failed' | 'blocked' | 'updated' | 'verified' | 'revoked' | 'pending'
    ok: boolean
    fromVersion: number
    toVersion: number
  }[]
}
export type Project = {
  project: string
  revision: string
  grantExpiries: number[]
  dir: string
  env: string
  bindings: Record<string, string>
  versions: Record<string, number>
  commands: string[][]
}
export type Audit = { time: number; action: string; target: string; ok: boolean }
export type EnvItem = { name: string; duplicateOf: string | null; sensitive: boolean }
export type Snapshot = { keys: Key[]; projects: Project[] }
export type NoticeFn = (text: string, failed?: boolean) => void
export type Refresh = (notice?: string) => Promise<void>
export type Scope = {
  ws: Workspace
  keys: Key[]
  projects: Project[]
  refresh: Refresh
  notify: NoticeFn
  loaded: boolean
}

export const idPattern = '^[a-zA-Z0-9_.\\-]{1,64}$'
export const envPattern = '^[A-Za-z_][A-Za-z0-9_]*$'

export async function rpc<T>(action: string, data: object = {}): Promise<T> {
  try {
    return await invoke<T>('dispatch', { action, data, locale: currentLocale() })
  } catch (err) {
    if (typeof err === 'string' && (err.startsWith('[VAULTCENTER_LOCKED] ') || /vaultcenter bloqueado/i.test(err))) {
      window.dispatchEvent(new Event('vaultcenter:locked'))
    }
    // Only the native dispatcher's sanitized messages may reach the WebView.
    throw new Error(typeof err === 'string' ? err.replace(/^\[VAULTCENTER_LOCKED\] /, '') : t('O aplicativo não conseguiu acessar o serviço local. Abra o VaultCenter pelo desktop.'))
  }
}

export function useTask() {
  const running = useRef(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  async function run(operation: () => Promise<void>) {
    if (running.current) return
    running.current = true
    setError('')
    setBusy(true)
    try { await operation() }
    catch (err) { setError(err instanceof Error ? err.message : t('A operação não foi concluída. Tente novamente.')) }
    finally { running.current = false; setBusy(false) }
  }
  return { run, busy, error, setError }
}

export function projectId(p: Pick<Project, 'project' | 'env'>) {
  return p.project + ':' + p.env
}

export function keyTitle(path: string) {
  const names = path.split('/').filter(Boolean)
  let name = names.at(-1) || path
  if (/^(api[-_]key|secret|token|password|key)$/i.test(name) && names.length > 1) name = names.at(-2)!
  if (name.toLowerCase() === 'openai') return 'OpenAI'
  return name.replace(/^./, c => c.toUpperCase())
}

export function projectTitle(p: Project, demo: boolean) {
  if (demo && p.project === 'capas') return t('Gerador de capas')
  if (demo && p.project === 'transcritor') return t('Transcritor')
  return p.project
}
export function basePath(prefix: string) {
  return prefix.replace(/\/+$/, '') + '/'
}

export function account(ws: Workspace) {
  return ws.demo ? t('Demonstração') : ws.local ? t('Neste dispositivo') : 'AWS •••• ' + ws.account.slice(-4)
}

export function spaceTitle(ws: Workspace) {
  return ws.demo ? t('Demonstração') : ws.local ? t('Cofre local') : ws.workspace
}

export function destination(ws: Workspace) {
  return ws.local ? t('Cofre local neste dispositivo') : ws.demo ? t('Demonstração') :
    t('{workspace} · {region} · conta final {digits}', {workspace:ws.workspace, region:ws.region, digits:ws.account.slice(-4)})
}

export function bindingsFor(projects: Project[], path: string) {
  return projects.flatMap(project => Object.keys(project.bindings).filter(name => project.bindings[name] === path)
    .map(name => ({ project, name, version: project.versions[name] })))
}
