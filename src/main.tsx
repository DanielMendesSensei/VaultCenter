import { initializeLanguage, t, useLanguage } from './i18n'
import { About, LanguagePicker } from './language'
import { useCallback, useEffect, useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import {
  Activity, ArrowLeft, Check, ChevronDown, CircleAlert, CirclePlay, Cloud, FileInput, Folder, KeyRound, LockKeyhole,
  Archive, HardDrive, Inbox, Plus, RefreshCw, RotateCcw, Settings2, ShieldCheck, X
} from 'lucide-react'
import { account, projectId, rpc, spaceTitle, useTask, type Audit, type Session, type Snapshot, type Workspace } from './api'
import { Connect, Gate, type ThemeProps } from './auth'
import { LocalBackup } from './backup'
import { KeyView } from './keys'
import { ImportForm, Projects } from './projects'
import { Requests, useRequestInbox } from './requests'
import { startReviewSignal } from './review-signal'
import { Brand, Empty, Loader, Modal, Notice, ThemeToggle, Trail, readableDate } from './ui'
import './base.css'
import './style.css'

const navigation = () => [
  { id:'keys', label:t('Chaves'), icon:KeyRound },
  { id:'projects', label:t('Projetos'), icon:Folder },
  { id:'requests', label:t('Pedidos da IA'), icon:Inbox },
  { id:'audit', label:t('Atividade'), icon:Activity },
  { id:'settings', label:t('Configurações'), icon:Settings2 },
] as const
type Page = ReturnType<typeof navigation>[number]['id']
type Screen = 'setup' | 'loading' | 'error' | 'locked' | 'vault'

const activityLabels = (): Record<string,string> => ({
  addWorkspace:t('Conta conectada'), copy:t('Cópia de chave'), reveal:t('Chave revelada'), read:t('Leitura'), save:t('Gravação de chave'),
  history:t('Consulta de versões'), restore:t('Restauração de versão'), bind:t('Edição de vínculos'), preview:t('Prévia de importação'),
  import:t('Importação'), importKey:t('Importação de chave'), export:t('Exportação'), approve:t('Autorização de comando'),
  revoke:t('Revogação de comando'), run:t('Execução'), request:t('Pedido de acesso'), doctor:t('Verificação de projeto'), compare:t('Comparação de chaves'),
  backupLocal:t('Backup criptografado'), recoverLocal:t('Recuperação do cofre'),
  rotationPolicy:t('Política atualizada'), rotationRun:t('Rotacionar agora'), rotationList:t('Rotação e alertas'),
  propose:t('Pedido da IA'), previewRequest:t('Prévia de pedido'), approveRequest:t('Aprovação de pedido'), rejectRequest:t('Recusa de pedido'),
})

function SpaceIcon({ws}: {ws:Workspace}) {
  const Icon = ws.demo ? CirclePlay : ws.local ? HardDrive : Cloud
  return <span className="symbol small"><Icon size={17}/></span>
}

function ActivityLog({ workspace, refreshId }: {workspace:string;refreshId:number}) {
  const labels = activityLabels()
  const [entries, setEntries] = useState<Audit[]>()
  const { error, busy, run } = useTask()
  function load() { void run(async () => setEntries(await rpc<Audit[]>('audit',{workspace}))) }
  useEffect(load, [refreshId])
  return <>
    <div className="heading"><h1>{t('Atividade')}</h1><small>{t('Eventos locais deste cofre, sem os valores das chaves.')}</small></div>
    {error && <><Notice kind="error">{error}</Notice><button onClick={load}>{t('Tentar novamente')}</button></>}
    {busy && !entries && <Loader>{t('Consultando registro local…')}</Loader>}
    {entries && !entries.length && <Empty title={t('Ainda não há eventos')} icon={Activity}>{t('Os próximos registros deste cofre aparecerão aqui.')}</Empty>}
    {entries && !!entries.length && <div className="panel">
      <table>
        <thead><tr><th>{t('Data e hora')}</th><th>{t('Ação')}</th><th>{t('Destino')}</th><th>{t('Resultado')}</th></tr></thead>
        <tbody>{entries.map((item, i) => <tr key={i}><td>{readableDate(item.time,true)}</td><td>{labels[item.action] || item.action}</td>
          <td><code>{item.target}</code></td><td>{item.ok ? <span className="current"><Check size={14}/> {t('Concluído')}</span> : <span className="stale">{t('Falhou')}</span>}</td></tr>)}</tbody>
      </table>
    </div>}
  </>
}

type ReviewSignal = {id:string; received:number}
type VaultProps = {
  ws:Workspace; spaces:Workspace[]; choose:(w:Workspace) => void; connect:(w:Workspace) => Promise<void>
  theme:ThemeProps; demo:() => void; lock:() => void; leave:() => void; restricted:boolean
  signal?:ReviewSignal; clearSignal:()=>void
}

function Vault({ ws, spaces, choose, theme, demo, lock, connect, leave, restricted, signal, clearSignal }: VaultProps) {
  const [page, setPage] = useState<Page>('keys')
  const [focus, setFocus] = useState('')
  const [modal, setModal] = useState<'import'|'connect'|'login'|'accounts'|'backup'|'recover'>()
  const [snapshot, setSnapshot] = useState<Snapshot>()
  const [pending, setPending] = useState(false)
  const [connecting, setConnecting] = useState(false)
  const [error, setError] = useState('')
  const [refreshId, setRefreshId] = useState(0)
  const inbox = useRequestInbox(ws, refreshId)
  const [toast, setToast] = useState<{text:string;failed:boolean}>()
  const seq = useRef(0)

  function notify(text: string, failed = false) { setToast({text, failed}) }
  useEffect(() => {
    if (!toast) return
    const timeout = window.setTimeout(() => setToast(undefined), 5500)
    return () => clearTimeout(timeout)
  }, [toast])

  const refresh = useCallback(async (message?:string) => {
    if (message) setToast({ text:message, failed:false })
    const request = ++seq.current
    setPending(true)
    setError('')
    setRefreshId(x => x+1)
    try {
      const data = {workspace:ws.workspace}
      const [keys,projects] = await Promise.all([rpc<Snapshot['keys']>('list', data),rpc<Snapshot['projects']>('projects',data)])
      if (request === seq.current) setSnapshot({ keys: keys.sort((a,b) => a.path.localeCompare(b.path)), projects })
    } catch (failure) {
      if (request === seq.current) {
        setSnapshot(undefined)
        setError(failure instanceof Error ? failure.message : t('Falha ao consultar o cofre.'))
      }
    } finally {
      if (request === seq.current) setPending(false)
    }
  }, [ws.workspace])
  useEffect(() => { void refresh(); return () => { seq.current++ } }, [refresh])

  const scope = { ws, keys:snapshot?.keys ?? [], projects:snapshot?.projects ?? [], refresh, notify, loaded:!!snapshot }
  const active = navigation().find(n => n.id === page)!
  const open = (next: Page, id = '') => { setPage(next); setFocus(id); setToast(undefined) }
  // A widget can request attention only. Wait for an authenticated, fresh
  // inbox response rather than trusting the ID or a cached pending list.
  useEffect(() => {
    if (signal && ws.local && !ws.demo) void inbox.reload()
  }, [signal,ws.local,ws.demo,inbox.reload])
  useEffect(() => {
    if (!signal) return
    if (!ws.local || ws.demo || modal || document.querySelector('dialog[open]') || error || inbox.error) {
      clearSignal()
      return
    }
    if (!snapshot || inbox.checkedAt < signal.received) return
    if (inbox.items?.some(item => item.id === signal.id && item.expires * 1000 > Date.now())) {
      open('requests',signal.id)
    }
    clearSignal()
  }, [signal,ws.local,ws.demo,modal,error,inbox.error,snapshot,inbox.items,inbox.checkedAt])
  const close = () => setModal(undefined)
  function add() {
    if (restricted) leave()
    else setModal('connect')
  }
  const aws = !ws.demo && !ws.local
  const status = ws.demo ? t('Simulação local') : error ? t('Cofre indisponível') : pending ? t('Consultando cofre') : ws.local ? t('Armazenamento local') : ws.region
  const alternate = aws && spaces.filter(w => !w.demo).findIndex(w => w.workspace === ws.workspace) % 2 === 1
  return <div className="shell" data-accent={alternate ? 'violet' : 'green'}>
    <aside className="side">
      <Brand/>
      <button className="space-picker" onClick={() => setModal('accounts')} aria-label={t('Escolher cofre')}>
        <SpaceIcon ws={ws}/>
        <span className="grow"><strong className="ell">{ws.demo ? t('Exemplos') : spaceTitle(ws)}</strong><small>{account(ws)}</small></span>
        <ChevronDown size={14}/>
      </button>
      <nav aria-label={t('Menu principal')}>
        {navigation().filter(item => item.id !== 'requests' || !ws.demo).map(({id,label,icon:Icon}) => <button key={id} aria-current={id === page ? 'page' : undefined} onClick={() => open(id)}>
          <Icon size={17}/>{label}
          {id === 'requests' && !!inbox.items?.length && <span className="request-count" aria-hidden="true">{inbox.items.length}</span>}
        </button>)}
      </nav>
      <div className="side-bottom">
        {ws.demo ? <button className="ghost" onClick={add}><Cloud size={16}/> {t('Conectar AWS')}</button> :
          <button className="ghost" onClick={() => setModal('import')} disabled={!snapshot || !!error}><FileInput size={16}/> {t('Importar .env')}</button>}
        <button className="ghost" onClick={restricted ? leave : lock}>
          {restricted ? <><ArrowLeft size={16}/> {t('Sair da demonstração')}</> : <><LockKeyhole size={16}/> {t('Bloquear cofre')}</>}
        </button>
      </div>
    </aside>
    <div className="workspace">
      <header className="topbar between">
        <div className="row compact"><span className="ell">{spaceTitle(ws)}</span><Trail value={active.label}/></div>
        <div className="row compact">
          <span className="status"><span className={'signal' + (error ? ' problem' : '')}/>{status}</span>
          <button className="icon-button" aria-label={t('Atualizar dados')} title={t('Atualizar dados')} disabled={pending} onClick={() => refresh()}>
            <RefreshCw size={16} className={pending ? 'spin' : ''}/>
          </button>
          <ThemeToggle {...theme}/>
        </div>
      </header>
      <main className="content" key={page}>
        <div className="page">
          {error && <div className="stack">
            <Notice kind="error">{error}</Notice>
            {ws.local && <p className="small">{t('Confira se o chaveiro do sistema está disponível e desbloqueado. O VaultCenter mantém os dados locais criptografados.')}</p>}
            <div className="row">
              <button className="mini" disabled={pending} onClick={() => refresh()}>{t('Tentar novamente')}</button>
              {aws && <button className="mini" onClick={() => setModal('login')}>{t('Renovar sessão')}</button>}
            </div>
          </div>}
          {(snapshot || !error || page === 'audit' || page === 'settings' || page === 'requests') &&
            (page === 'keys' ? <KeyView scope={scope} focusPath={focus} clearFocus={() => setFocus('')} openProject={p => open('projects',projectId(p))} recover={() => setModal('recover')} importEnv={() => setModal('import')}/> :
             page === 'projects' ? <Projects scope={scope} focus={focus} openKey={path => open('keys',path)}/> :
             page === 'requests' ? <Requests scope={scope} inbox={inbox} focusId={focus} clearFocus={() => setFocus('')}/> :
             page === 'audit' ? <ActivityLog workspace={ws.workspace} refreshId={refreshId}/> :
             <>
               <div className="heading"><h1>{t('Configurações')}</h1><small>{t('Conexão e proteção de acesso')}</small></div>
               <section className="panel settings"><LanguagePicker/></section>
               <section className="panel settings">
                 <div className="between"><h2 className="row"><SpaceIcon ws={ws}/>{spaceTitle(ws)}</h2><button className="mini" onClick={() => setModal('accounts')}>{t('Trocar cofre')}</button></div>
                 {ws.demo ? <p>{t('Os exemplos usam um banco local isolado. As alterações ficam no dispositivo e não acessam a AWS.')}</p> :
                   ws.local ? <p>{t('Os valores ficam criptografados neste computador. O chaveiro do sistema guarda a chave de criptografia. Conectar a AWS cria um cofre separado, sem enviar suas chaves locais.')}</p> :
                   <dl>{[[t('Perfil'),ws.profile],[t('Conta AWS'),ws.account],[t('Região'),ws.region],[t('Pasta'),ws.prefix],[t('Chave KMS'),ws.kmsKeyId || t('Sem exigência de chave própria')]].map(([k,v]) => <div key={k}><dt>{k}</dt><dd><code>{v}</code></dd></div>)}</dl>}
                 <div className="row wrap">
                   <button onClick={add}><Plus size={15}/> {t('Conectar AWS')}</button>
                   {aws && <button onClick={() => setModal('login')}><RefreshCw size={15}/> {t('Renovar sessão')}</button>}
                 </div>
               </section>
               {ws.local && <section className="panel settings">
                 <h3 className="row"><Archive size={18}/> {t('Backup e recuperação')}</h3>
                 <p>{t('Salve uma cópia criptografada das chaves e de todas as versões para recuperar o acesso em outro computador. A recuperação exige um cofre local vazio.')}</p>
                 <div className="row wrap">
                   <button onClick={() => setModal('backup')} disabled={pending || !snapshot?.keys.length}><Archive size={15}/> {t('Criar backup')}</button>
                   <button onClick={() => setModal('recover')} disabled={pending || snapshot?.keys.length !== 0}><RotateCcw size={15}/> {t('Recuperar backup')}</button>
                 </div>
               </section>}
               <section className="panel settings">
                 <h3 className="row"><ShieldCheck size={18}/> {t('Segurança local')}</h3>
                 <p>{t('A janela bloqueia após cinco minutos sem uso. O terminal e os agentes podem iniciar comandos autorizados até a expiração ou revogação. Revise as permissões em Projetos. O bloqueio não encerra processos em execução nem restringe o acesso direto ao sistema ou à AWS.')}</p>
                 <p>{t('Ao copiar uma chave, o VaultCenter tenta apagar o valor da área de transferência em 30 segundos. Evite gerenciadores que guardam o histórico de cópias.')}</p>
               </section>
               <About/>
             </>)}
        </div>
      </main>
    </div>
    {modal === 'accounts' && <Modal title={t('Escolher cofre')} close={close}>
      <div className="stack">
        {spaces.map(item => <button key={item.workspace} className="space-choice" onClick={() => { close(); choose(item) }}>
          <SpaceIcon ws={item}/>
          <span className="grow"><strong>{spaceTitle(item)}</strong><small>{item.demo ? t('Somente exemplos locais') : item.local ? t('Neste dispositivo · Chaveiro do sistema') : account(item) + ' · ' + item.region + ' · ' + item.prefix}</small></span>
          {item.workspace === ws.workspace && <Check size={16}/>}
        </button>)}
        {!spaces.some(w => w.demo) && <button onClick={() => {close();demo()}}><CirclePlay size={16}/> {t('Abrir demonstração')}</button>}
        <button className="primary" onClick={add}><Plus size={15}/>{t('Conectar AWS')}</button>
      </div>
    </Modal>}
    {modal === 'import' && snapshot && <ImportForm scope={scope} close={close}/>}
    {ws.local && (modal === 'backup' || modal === 'recover') && <LocalBackup scope={scope} recover={modal === 'recover'} close={close}/>}
    {(modal === 'connect' || modal === 'login') &&
      <Modal title={modal === 'login' ? t('Renovar sessão da AWS') : t('Conectar conta AWS')} close={close} busy={connecting}>
        <Connect current={modal === 'login' ? ws : undefined} close={close} onBusy={setConnecting} done={async w => {
          close()
          if (w.workspace === ws.workspace) await refresh(t('Sessão verificada.'))
          else await connect(w)
        }}/>
      </Modal>}
    {toast && <div role="status" className="toast row">{toast.failed ? <CircleAlert size={16}/> : <Check size={16}/>}<span>{toast.text}</span>
      <button className="icon-button" aria-label={t('Dispensar aviso')} onClick={() => setToast(undefined)}><X size={15}/></button>
    </div>}
  </div>
}

function App() {
  useLanguage()
  const [dark, setDark] = useState(() => {
    const stored = localStorage.getItem('vaultcenter-theme')
    return stored ? stored === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches
  })
  const [screen, setScreen] = useState<Screen>('loading')
  const [spaces, setSpaces] = useState<Workspace[]>([])
  const [ws, setWorkspace] = useState<Workspace>()
  const [restricted, setRestricted] = useState(true)
  const [signal, setSignal] = useState<ReviewSignal>()
  useEffect(() => {
    const receive = (event:Event) => {
      const id:unknown = (event as CustomEvent).detail
      if (typeof id === 'string' && /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(id)
          && !document.querySelector('dialog[open]')) setSignal({id,received:Date.now()})
    }
    window.addEventListener('vaultcenter-review',receive)
    const stop = startReviewSignal()
    return () => { stop(); window.removeEventListener('vaultcenter-review',receive) }
  }, [])
  const { error, setError, run, busy } = useTask()
  const epoch = useRef(0)
  const theme = { dark, toggle:() => { localStorage.setItem('vaultcenter-theme', dark ? 'light' : 'dark'); setDark(!dark) } }
  useEffect(() => {document.documentElement.dataset.theme = dark ? 'dark' : 'light'},[dark])
  function reset(mode: 'setup'|'locked'|'error') {
    epoch.current++
    setWorkspace(undefined)
    setRestricted(true)
    setSpaces([])
    setScreen(mode)
    if (mode !== 'error') setError('')
  }
  function choose(item: Workspace) {
    setWorkspace(item)
    setScreen('vault')
    setError('')
  }
  async function loadAccounts() {
    const token = epoch.current
    const accounts = await rpc<Workspace[]>('workspaces')
    if (epoch.current !== token) return
    const primary = accounts.find(item => item.local && !item.demo)
    if (!primary) throw new Error(t('Não foi possível localizar o cofre local. Verifique a instalação do VaultCenter.'))
    setRestricted(false)
    setSpaces(accounts)
    choose(primary)
  }
  function inspect() {
    void run(async () => {
      try {
        const session = await rpc<Session>('session')
        if (!session.configured || session.locked) reset(session.configured ? 'locked' : 'setup')
        else await loadAccounts()
      } catch (err) {
        reset('error')
        throw err
      }
    })
  }
  useEffect(() => { inspect() }, [])
  useEffect(() => {
    if (restricted) return
    let active = true
    let last = 0
    const expire = () => { if (active) reset('locked') }
    const heartbeat = () => {
      const now = Date.now()
      if (now - last < 30000 || !document.hasFocus()) return
      last = now
      void rpc('activity').catch(expire)
    }
    const check = () => { void rpc<Session>('session').then(s => { if (s.locked) expire() }).catch(expire) }
    const timer = window.setInterval(check, 5000)
    const events = ['pointerdown','keydown','wheel','pointermove']
    events.forEach(ev => window.addEventListener(ev,heartbeat,{passive:true}))
    window.addEventListener('vaultcenter:locked',expire)
    window.addEventListener('focus',check)
    return () => {
      active = false
      window.clearInterval(timer)
      events.forEach(ev => window.removeEventListener(ev,heartbeat))
      window.removeEventListener('vaultcenter:locked',expire)
      window.removeEventListener('focus',check)
    }
  }, [restricted])
  function demo() {
    const token = epoch.current
    void run(async () => {
      const demoWs = await rpc<Workspace>('addWorkspace', { workspace:'demo', demo:true })
      if (token !== epoch.current) return
      setSpaces(prev => [...prev.filter(w => !w.demo),demoWs])
      choose(demoWs)
    })
  }
  function lock() {
    reset('locked')
    void rpc('lock').catch(() => setError(t('Confira o bloqueio no aplicativo antes de sair.')))
  }
  async function connect(item: Workspace) {
    setSpaces(prev => [...prev.filter(w => w.workspace !== item.workspace), item])
    choose(item)
  }
  const leave = () => { reset('locked'); inspect() }
  if (screen === 'vault' && ws) return <Vault key={ws.workspace} {...{ ws, spaces, choose, theme, demo, lock, connect, leave, restricted, signal }} clearSignal={() => setSignal(undefined)}/>
  return <Gate mode={screen === 'vault' ? 'loading' : screen} demo={demo} theme={theme} error={error} busy={busy} retry={inspect}
    submit={password => run(async () => {
      await rpc(screen === 'setup' ? 'setup' : 'unlock', { password })
      try { await loadAccounts() } catch (err) { reset('error'); throw err }
    })}/>
}

void initializeLanguage().then(() => createRoot(document.getElementById('root')!).render(<App/>))
