import { ExternalLink, Languages } from 'lucide-react'
import { version } from '../package.json'
import { rpc, useTask } from './api'
import { isMachineTranslated, languages, setLanguage, t, useLanguage } from './i18n'
import { Notice } from './ui'

export function LanguagePicker({compact = false}: {compact?: boolean}) {
  const {preference} = useLanguage()
  return <label className={'language-picker' + (compact ? ' compact' : '')}>
    <span className="row compact"><Languages size={17} aria-hidden="true"/>
      <span className={compact ? 'visually-hidden' : ''}>{t('Idioma')}</span>
    </span>
    <select value={preference} onChange={event => setLanguage(event.target.value)}>
      <option value="">{t('Idioma do sistema')}</option>
      {languages.map(({code, name, rtl}) =>
        <option value={code} lang={code} dir={rtl ? 'rtl' : 'ltr'} key={code}>{name}</option>)}
    </select>
  </label>
}

export function About() {
  const {language} = useLanguage()
  const { run, busy, error } = useTask()
  function open(target: 'site' | 'source') {
    void run(() => rpc<void>('openAboutLink', {target}))
  }
  return <section className="panel settings about" aria-labelledby="about-title">
    <div className="row">
      <img src="/vaultcenter.png" width="48" height="48" alt=""/>
      <div className="grow">
        <h2 id="about-title">{t('Sobre o VaultCenter')}</h2>
        <small>{t('Versão {version}', {version})} · {t('Licença MIT')}</small>
      </div>
    </div>
    <p>{t('Guarde suas chaves em um cofre local protegido pelo chaveiro do sistema e compartilhe-as entre projetos. A conexão com a AWS é opcional.')}</p>
    {isMachineTranslated(language.code) &&
      <small className="row compact"><Languages size={14}/>{t('Tradução automática. Confira os detalhes antes de aprovar pedidos.')}</small>}
    <div className="row wrap">
      <strong dir="ltr">Daniel Mendes</strong>
      <button className="link" dir="ltr" disabled={busy} onClick={() => open('site')}>senseidanielmendes.com<ExternalLink size={13}/></button>
      <button className="link" disabled={busy} onClick={() => open('source')}>{t('Código-fonte')}<ExternalLink size={13}/></button>
    </div>
    {error && <Notice kind="error">{error}</Notice>}
  </section>
}
