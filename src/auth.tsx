import { useEffect, useState, type FormEvent } from 'react'
import { ArrowRight, Check, CirclePlay, Cloud, HardDrive, Folder, KeyRound, LockKeyhole, RefreshCw, ShieldCheck } from 'lucide-react'
import { basePath, idPattern, rpc, useTask, type Workspace } from './api'
import { Brand, Field, Loader, Notice, ThemeToggle } from './ui'

export type ThemeProps = { dark: boolean; toggle: () => void }

function Sample() {
  return <aside className="sample" aria-label="Exemplo de chave compartilhada">
    <div className="sample-top"><span className="row compact"><HardDrive size={16}/> Cofre local</span><small>Exemplo</small></div>
    <div className="sample-body">
      <div className="row"><span className="symbol"><KeyRound size={23}/></span>
        <div className="grow"><h2 className="row compact">OpenAI <span className="version">v1</span></h2><code>/local/shared/openai</code></div>
      </div>
      <div className="tree">
        {['Transcritor', 'Gerador de capas'].map((title, i) => <div className="branch" key={title}>
          <Folder size={17}/><div className="grow"><strong>{title}</strong><code>{i === 0 ? 'OPENAI_API_KEY' : 'IMAGE_PROVIDER_KEY'}</code></div>
          <span className="current"><Check size={14}/> v1</span>
        </div>)}
      </div>
      <small className="row compact"><LockKeyhole size={13}/> Uma chave, dois projetos</small>
    </div>
  </aside>
}

export function Gate({ mode, submit, demo, error, busy, theme, retry }: {
  mode: 'setup' | 'locked' | 'error' | 'loading'; submit: (password: string) => void
  demo: () => void; error: string; busy: boolean; theme: ThemeProps; retry: () => void
}) {
  const [validation, setValidation] = useState('')
  const setup = mode === 'setup'
  function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = event.currentTarget
    const data = new FormData(form)
    const password = String(data.get('password'))
    if (setup && password !== data.get('confirm')) {
      setValidation('As senhas não coincidem. Confira a confirmação.')
      return
    }
    if (setup && Array.from(password.trim()).length < 12) {
      setValidation('Use pelo menos 12 caracteres na senha local.')
      return
    }
    setValidation('')
    form.reset()
    submit(password)
  }
  return <main className="entrance">
    <div className="between"><Brand/><ThemeToggle {...theme}/></div>
    <div className="entry-grid">
      <section className="entry-main">
        {mode === 'loading' ? <Loader>Abrindo o VaultCenter…</Loader> : mode === 'error' ?
          <><h1>Não foi possível abrir o VaultCenter</h1><Notice kind="error">{error}</Notice><button onClick={retry}><RefreshCw size={16}/> Tentar novamente</button></>
          : <>
            <div>
              <h1>{setup ? 'Crie sua senha local' : 'Desbloqueie seu cofre'}</h1>
              <p>{setup ? 'Seu cofre funciona offline. O chaveiro do sistema protege a chave de criptografia e a senha controla o acesso pelo VaultCenter. A AWS é opcional.' : 'Use sua senha do VaultCenter para acessar as chaves e os projetos deste dispositivo.'}</p>
            </div>
            <form className="stack" onSubmit={onSubmit} autoComplete="off">
              <Field label="Senha local">
                <input autoFocus required name="password" type="password" autoComplete={setup ? 'new-password' : 'current-password'}
                  minLength={setup ? 12 : 1} placeholder={setup ? 'Pelo menos 12 caracteres' : 'Digite sua senha'} disabled={busy}/>
              </Field>
              {setup && <Field label="Confirme a senha"><input type="password" name="confirm" autoComplete="new-password" required disabled={busy}/></Field>}
              {(validation || error) && <Notice kind="error">{validation || error}</Notice>}
              <button type="submit" className="primary" disabled={busy}>{busy ? <Loader>Aguarde</Loader> : <>{setup ? 'Criar senha e continuar' : 'Desbloquear'}<ArrowRight size={16}/></>}</button>
            </form>
            <button type="button" disabled={busy} onClick={demo}><CirclePlay size={16}/> Experimentar com dados de exemplo</button>
          </>}
      </section>
      <Sample/>
    </div>
    <small className="row compact"><ShieldCheck size={15}/> A janela bloqueia após cinco minutos sem uso. As autorizações já concedidas continuam até expirar ou serem revogadas.</small>
  </main>
}

type ConnectProps = { close: () => void; done: (ws: Workspace) => Promise<void>; current?: Workspace; onBusy?: (busy:boolean) => void }

export function Connect({ close, done, current, onBusy }: ConnectProps) {
  const { run, busy, error, setError } = useTask()
  const [profiles, setProfiles] = useState<string[] | null>(null)
  const [profile, setProfile] = useState(current?.profile || '')
  const [region, setRegion] = useState(current?.region || 'us-east-1')
  const [sso, setSso] = useState(true)
  const [account, setAccount] = useState('')
  const [name, setName] = useState('')
  const [prefix, setPrefix] = useState('')
  const [kmsKeyId, setKmsKeyId] = useState('')
  const [loginOffered, setLoginOffered] = useState(Boolean(current))
  useEffect(() => { onBusy?.(busy); return () => onBusy?.(false) }, [busy, onBusy])

  function loadProfiles() {
    void run(async () => {
      const items = await rpc<string[]>('profiles')
      setProfiles(items)
      setProfile(items[0] ?? '')
    })
  }
  useEffect(() => { if (!current) loadProfiles() }, [])

  function identify(login: boolean) {
    void run(async () => {
      try {
        const result = await rpc<{ account: string }>(login ? 'login' : 'identify', { profile, region: region.trim(), sso })
        if (current) {
          if (result.account !== current.account) throw new Error('Esta sessão pertence a outra conta. Confira o perfil e entre novamente.')
          return done(current)
        }
        setAccount(result.account)
        setName(profile.replace(/[^A-Za-z0-9_.-]/g, '-').slice(0, 64))
        setLoginOffered(false)
      } catch (failure) {
        setLoginOffered(true)
        throw failure
      }
    })
  }
  function onSubmit(event: FormEvent) {
    event.preventDefault()
    if (!account) return identify(false)
    void run(async () => {
      if (name === 'demo' || name === 'local') throw new Error('Escolha outro nome. Os identificadores demo e local são reservados.')
      if (!prefix.trim().startsWith('/') || prefix.includes('//')) throw new Error('Use um caminho absoluto iniciado por uma barra, sem segmentos vazios.')
      const key = kmsKeyId.trim()
      if (key) {
        const arn = /^arn:[a-z0-9-]+:kms:([a-z0-9-]+):(\d{12}):key\/(?:[a-f0-9]{8}-(?:[a-f0-9]{4}-){3}[a-f0-9]{12}|mrk-[a-f0-9]{32})$/.exec(key)
        if (!arn || arn[1] !== region.trim() || arn[2] !== account) throw new Error('Use o ARN completo de uma chave KMS desta conta e região.')
      }
      const ws = await rpc<Workspace>('addWorkspace', { workspace: name, profile, region: region.trim(), account, prefix: basePath(prefix.trim()) === '/' ? '/' : prefix.trim().replace(/\/+$/, ''), demo: false, ...(key ? {kmsKeyId:key} : {}) })
      await done(ws)
    })
  }
  const canIdentify = Boolean(profile && region.trim())
  return <form className="stack" onSubmit={onSubmit}>
    {current ? <p>Renove a sessão de <strong>{current.profile}</strong> em <code>{current.region}</code>. A conta validada precisa terminar em {current.account.slice(-4)}.</p>
      : !account ? <>
        <p>Escolha um perfil da AWS CLI com acesso restrito ao ambiente. As chaves locais permanecem neste dispositivo.</p>
        <Field label="Perfil da AWS">
          <div className="row">
            <select value={profile} onChange={e => { setProfile(e.target.value); setError(''); setLoginOffered(false) }} disabled={busy || !profiles?.length} required>
              {!profiles?.length && <option value="">{profiles ? 'Nenhum perfil encontrado' : 'Perfis da AWS'}</option>}
              {profiles?.map(p => <option value={p} key={p}>{p}</option>)}
            </select>
            <button type="button" className="icon-button" aria-label="Atualizar perfis" onClick={loadProfiles} disabled={busy}><RefreshCw size={16}/></button>
          </div>
        </Field>
        {profiles && !profiles.length && <Notice>Configure um perfil no terminal com <code>aws configure sso</code> ou <code>aws login --profile pessoal</code>. Depois, atualize a lista.</Notice>}
        <Field label="Região"><input aria-label="Região" required disabled={busy} value={region} onChange={e => setRegion(e.target.value)} pattern="[a-z0-9]+(-[a-z0-9]+)+-[0-9]+" spellCheck={false}/></Field>
      </> : <>
        <Notice kind="success">Conta AWS <strong>{account}</strong> verificada pelo perfil <strong>{profile}</strong> em {region}.</Notice>
        <Field label="Nome do cofre AWS" hint="Use até 64 letras sem acento, números, pontos, hífens ou sublinhados.">
          <input value={name} onChange={e => setName(e.target.value)} required pattern={idPattern} disabled={busy}/>
        </Field>
        <Field label="Pasta de parâmetros" hint="Use /personal ou /projeto para limitar a consulta. A raiz / inclui todos os caminhos permitidos para esse perfil.">
          <input value={prefix} placeholder="/projeto/dev" onChange={e => setPrefix(e.target.value)} className="mono" required disabled={busy} spellCheck={false}/>
        </Field>
        <Field label="ARN da chave KMS (opcional)" hint="Se sua equipe exige uma chave própria, informe o ARN completo para o VaultCenter exigir essa chave.">
          <input value={kmsKeyId} placeholder="arn:aws:kms:…:key/…" onChange={e => setKmsKeyId(e.target.value)} className="mono" disabled={busy} spellCheck={false}/>
        </Field>
      </>}
    {error && <Notice kind="error">{error}</Notice>}
    {loginOffered && !account && <div className="stack inset">
      <Field label="Método de login">
        <select value={sso ? 'sso' : 'console'} onChange={e => setSso(e.target.value === 'sso')} disabled={busy}>
          <option value="sso">IAM Identity Center (SSO)</option><option value="console">Console da AWS (aws login)</option>
        </select>
      </Field>
      <button type="button" disabled={busy || !canIdentify} onClick={() => identify(true)}><Cloud size={16}/> Entrar pelo navegador</button>
      {busy && <small>Se o navegador pedir autorização, confira a conta antes de continuar.</small>}
    </div>}
    <div className="actions">
      <button type="button" disabled={busy} onClick={close}>Cancelar</button>
      {account && <button type="button" disabled={busy} onClick={() => {setAccount(''); setError('') }}>Voltar</button>}
      <button className="primary" disabled={!canIdentify || busy}>{busy ? <Loader>Aguarde</Loader> : account ? 'Conectar cofre' : 'Verificar conta'}</button>
    </div>
  </form>
}
