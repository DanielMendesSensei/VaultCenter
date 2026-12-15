import { t, dateLocales, isMachineTranslated, previewEnglish, useLanguage } from './i18n'
import { useEffect, useId, useRef, type ReactNode } from 'react'
import { AlertCircle, Check, ChevronRight, LoaderCircle, Moon, Sun, X, type LucideIcon } from 'lucide-react'

export function Brand() {
  return <div className="brand"><img src="/vaultcenter.png" alt="" width="35" height="35" style={{borderRadius:'22%'}}/>VaultCenter</div>
}

export function ThemeToggle({ dark, toggle }: { dark: boolean; toggle: () => void }) {
  const label = dark ? t('Usar tema claro') : t('Usar tema escuro')
  return <button type="button" className="icon-button" aria-label={label} title={label} onClick={toggle}>
    {dark ? <Sun size={17}/> : <Moon size={17}/>}
  </button>
}

export function Loader({ children }: { children?: ReactNode }) {
  return <span className="row compact" role="status"><LoaderCircle size={16} className="spin"/>{children}</span>
}

export function Notice({ children, kind = 'info' }: { children: ReactNode; kind?: 'error' | 'info' | 'success' | 'warning' }) {
  return <div className={'notice ' + kind} role={kind === 'error' ? 'alert' : 'status'}>
    {kind === 'success' ? <Check size={16}/> : <AlertCircle size={16}/>}<div>{children}</div>
  </div>
}

export function Empty({ icon: Icon, title, children, action }: {
  icon: LucideIcon; title: string; children: ReactNode; action?: ReactNode
}) {
  return <div className="empty">
    <span className="symbol"><Icon size={22}/></span>
    <h3>{title}</h3>
    <p>{children}</p>
    {action}
  </div>
}

export function Modal({ title, children, close, busy = false, wide = false }: {
  title: string; children: ReactNode; close: () => void; busy?: boolean; wide?: boolean
}) {
  const dialog = useRef<HTMLDialogElement>(null)
  const { language, original } = useLanguage()
  const label = useId()
  useEffect(() => {
    const element = dialog.current!
    element.showModal()
    element.querySelector<HTMLElement>('[data-focus]')?.focus()
    return () => { element.close(); previewEnglish(false) }
  }, [])
  return <dialog ref={dialog} className={wide ? 'wide' : ''} aria-labelledby={label}
    onCancel={event => { event.preventDefault(); if (!busy) close() }}>
    <header className="between">
      <h2 id={label}>{title}</h2>
      <div className="row compact">
        {(original || isMachineTranslated(language.code)) &&
          <button type="button" className="mini ghost" lang={original?.code ?? 'en'} disabled={busy}
            onClick={() => previewEnglish(!original)}>{original?.name ?? 'English'}</button>}
        <button type="button" className="icon-button" disabled={busy} onClick={close} aria-label={t('Fechar')}><X size={18}/></button>
      </div>
    </header>
    {children}
  </dialog>
}

export function Field({ label, hint, children }: { label: string; hint?: ReactNode; children: ReactNode }) {
  return <label className="field"><span>{label}</span>{children}{hint && <small>{hint}</small>}</label>
}

export function PasswordField({busy}: {busy: boolean}) {
  return <Field label={t('Senha local')}>
    <input data-focus name="password" type="password" autoComplete="off" required disabled={busy}/>
  </Field>
}

export function takePassword(form: HTMLFormElement) {
  const input = form.elements.namedItem('password') as HTMLInputElement
  const password = input.value
  input.value = ''
  return password
}

export function Actions({ busy, label, close, disabled, children }: {
  busy: boolean; label: string; close: () => void; disabled?: boolean; children?: ReactNode
}) {
  return <footer className="actions">{children}
    <button type="button" onClick={close} disabled={busy}>{t('Cancelar')}</button>
    <button type="submit" className="primary" disabled={disabled || busy}>{busy ? <Loader>{t('Aguarde')}</Loader> : label}</button>
  </footer>
}

export function Trail({ value }: { value: string }) {
  return <span className="trail"><ChevronRight size={14}/><span>{value}</span></span>
}

export function readableDate(input?: number | string | null, withTime = false) {
  if (input == null) return t('Sem registro')
  const d = new Date(typeof input === 'number' && input < 1e12 ? input * 1000 : input)
  if (Number.isNaN(d.getTime())) return t('Sem registro')
  return new Intl.DateTimeFormat(dateLocales(), withTime
    ? { dateStyle: 'short', timeStyle: 'short' }
    : { day: '2-digit', month: 'short', year: 'numeric' }).format(d)
}
