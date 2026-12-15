import { rpc } from './api'

// No URL protocol, local web server or WebView navigation. The native listener
// verifies the request and returns a one-shot ID after the vault is unlocked.
export function startReviewSignal(): () => void {
  let stopped = false
  let timer = 0
  async function poll() {
    if (stopped) return
    if (document.visibilityState === 'visible' && !document.querySelector('dialog[open]')) {
      try {
        const id = await rpc<unknown>('takeReviewSignal')
        if (!stopped && typeof id === 'string') {
          window.dispatchEvent(new CustomEvent('vaultcenter-review', { detail: id }))
        }
      } catch { /* The existing inbox stays available on older native hosts. */ }
    }
    if (!stopped) timer = window.setTimeout(poll, 1500)
  }
  // Defer the first poll so React's development remount cannot consume a hint.
  timer = window.setTimeout(poll, 200)
  return () => { stopped = true; window.clearTimeout(timer) }
}
