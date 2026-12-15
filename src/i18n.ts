/// <reference types="vite/client" />
import { useSyncExternalStore } from 'react'
import english from './locales/en.json'
import languageList from './locales/languages.json'

type Language = {code:string; name:string; rtl:boolean}
type Messages = Record<string, string>
type LanguageState = {preference:string; language:Language; messages:Messages; original?:Language}
export const languages: readonly Language[] = languageList
const source = 'pt-BR'
const fallback = languages.find(item => item.code === 'en')!
const storageKey = 'vaultcenter-language'
const catalogs = import.meta.glob<Messages>(['./locales/*.json', '!./locales/languages.json', '!./locales/en.json'], {import:'default'})
const listeners = new Set<() => void>()
let state: LanguageState = {preference:'', language:fallback, messages:english}
let previous: LanguageState | undefined
let revision = 0

function matchLanguage(tag: string): Language | undefined {
  try {
    const locale = new Intl.Locale(tag)
    const exact = languages.find(item => new Intl.Locale(item.code).baseName === locale.baseName)
    if (exact) return exact
    const candidates = languages.filter(item => new Intl.Locale(item.code).language === locale.language)
    if (candidates.length > 1) {
      const script = locale.maximize().script
      return candidates.find(item => new Intl.Locale(item.code).maximize().script === script) ?? candidates[0]
    }
    return candidates[0]
  } catch { return undefined }
}

function systemLanguage() {
  for (const tag of navigator.languages?.length ? navigator.languages : [navigator.language]) {
    const language = matchLanguage(tag)
    if (language) return language
  }
  return fallback
}

async function activate(preference: string) {
  const request = ++revision
  const choice = languages.find(item => item.code === preference)
  let language = choice ?? systemLanguage()
  let messages: Messages = english
  if (language.code === source) messages = {}
  else if (language.code !== fallback.code) {
    // Load only the selected, bundled catalog, never a user-supplied path.
    try { messages = await catalogs[`./locales/${language.code}.json`]() }
    catch { language = fallback }
  }
  if (request !== revision) return
  previous = undefined
  display({preference: choice ? language.code : '', language, messages})
}

function display(next: LanguageState) {
  state = next
  document.documentElement.lang = next.language.code
  document.documentElement.dir = next.language.rtl ? 'rtl' : 'ltr'
  for (const listener of listeners) listener()
}

// Show the reviewed English wording for the life of a dialog without changing
// saved preferences, duplicating a form or remounting password inputs.
export function previewEnglish(enabled: boolean) {
  if (enabled && !previous) {
    previous = state
    display({...state, original:state.language, language:fallback, messages:english})
  } else if (!enabled && previous) {
    const saved = previous
    previous = undefined
    display(saved)
  }
}

export function isMachineTranslated(code: string) {
  return !['pt-BR', 'en', 'es', 'fr'].includes(code)
}

export async function initializeLanguage() {
  await activate(localStorage.getItem(storageKey) ?? '')
  window.addEventListener('languagechange', () => {
    if (!localStorage.getItem(storageKey)) void activate('')
  })
}

export function setLanguage(code: string) {
  if (code && !languages.some(item => item.code === code)) return
  if (code) localStorage.setItem(storageKey, code)
  else localStorage.removeItem(storageKey)
  void activate(code)
}

function subscribe(listener: () => void) {
  listeners.add(listener)
  return () => { listeners.delete(listener) }
}

export function useLanguage() { return useSyncExternalStore(subscribe, () => state) }
export function currentLocale() { return state.language.code }

// Some WebViews lack regional formatting data for these language varieties.
// Try the selected language first, then a related locale with the same script.
const dateFallback: Record<string, string> = {
  arz:'ar-EG', apc:'ar-LB', apd:'ar-SD', arq:'ar-DZ', ary:'ar-MA', pnb:'pa-Arab-PK',
  wuu:'zh-CN', cjy:'zh-CN', hsn:'zh-CN', nan:'zh-TW', hak:'zh-TW',
}
export function dateLocales() {
  const code = currentLocale()
  return [code, dateFallback[code] ?? 'en', 'en']
}

export function t(key: string, values?: Record<string, string | number>): string {
  const template = currentLocale() === source ? key : state.messages[key] ?? (english as Messages)[key] ?? key
  if (!values) return template
  // Single-pass text replacement keeps values inert, even if they contain braces
  // or dollar signs. Isolate identifiers from surrounding right-to-left text.
  return template.replace(/\{(\w+)\}/g, (token, name: string) => {
    if (!Object.hasOwn(values, name)) return token
    const value = String(values[name])
    return state.language.rtl ? '\u2068' + value + '\u2069' : value
  })
}
