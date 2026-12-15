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
import { Brand, Empty, Loader, Modal, Notice, ThemeToggle, Trail, readableDate } from './ui'
import './base.css'
import './style.css'

const nav = [
  { id:'keys', label:'Chaves', icon:KeyRound },
  { id:'projects', label:'Projetos', icon:Folder },
  { id:'requests', label:'Pedidos da IA', icon:Inbox },
  { id:'audit', label:'Atividade', icon:Activity },
  { id:'settings', label:'Configurações', icon:Settings2 },
] as const
type Page = typeof nav[number]['id']
type Screen = 'setup' | 'loading' | 'error' | 'locked' | 'vault'

const labels:Record<string,string> = {
  addWorkspace:'Conta conectada', copy:'Cópia de chave', reveal:'Chave revelada', read:'Leitura', save:'Gravação de chave',
  history:'Consulta de versões', restore:'Restauração de versão', bind:'Edição de vínculos', preview:'Prévia de importação',
  import:'Importação', importKey:'Importação de chave', export:'Exportação', approve:'Autorização de comando',
  revoke:'Revogação de comando', run:'Execução', request:'Pedido de acesso', doctor:'Verificação de projeto', compare:'Comparação de chaves',
  backupLocal:'Backup criptografado', recoverLocal:'Recuperação do cofre',
  propose:'Pedido da IA', previewRequest:'Prévia de pedido', approveRequest:'Aprovação de pedido', rejectRequest:'Recusa de pedido',
}

function SpaceIcon({ws}: {ws:Workspace}) {
  const Icon = ws.demo ? CirclePlay : ws.local ? HardDrive : Cloud
  return <span className="symbol small"><Icon size={17}/></span>
}

function ActivityLog({ workspace, refreshId }: {workspace:string;refreshId:number}) {
  const [entries, setEntries] = useState<Audit[]>()
  const { error, busy, run } = useTask()
  function load() { void run(async () => setEntries(await rpc<Audit[]>('audit',{workspace}))) }
  useEffect(load, [refreshId])
  return <>
    <div className="heading"><h1>Atividade</h1><small>Eventos locais deste cofre, sem os valores das chaves.</small></div>
    {error && <><Notice kind="error">{error}</Notice><button onClick={load}>Tentar novamente</button></>}
    {busy && !entries && <Loader>Consultando registro local…</Loader>}
    {entries && !entries.length && <Empty title="Ainda não há eventos" icon={Activity}>Os próximos registros deste cofre aparecerão aqui.</Empty>}
    {entries && !!entries.length && <div className="panel">
      <table>
        <thead><tr><th>Data e hora</th><th>Ação</th><th>Destino</th><th>Resultado</th></tr></thead>
        <tbody>{entries.map((item, i) => <tr key={i}><td>{readableDate(item.time,true)}</td><td>{labels[item.action] || item.action}</td>
          <td><code>{item.target}</code></td><td>{item.ok ? <span className="current"><Check size={14}/> Concluído</span> : <span className="stale">Falhou</span>}</td></tr>)}</tbody>
      </table>
    </div>}
  </>
}

type VaultProps = {
  ws:Workspace; spaces:Workspace[]; choose:(w:Workspace) => void; connect:(w:Workspace) => Promise<void>
  theme:ThemeProps; demo:() => void; lock:() => void; leave:() => void; restricted:boolean
}

function Vault({ ws, spaces, choose, theme, demo, lock, connect, leave, restricted }: VaultProps) {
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
        setError(failure instanceof Error ? failure.message : 'Falha ao consultar o cofre.')
      }
    } finally {
      if (request === seq.current) setPending(false)
    }
  }, [ws.workspace])
  useEffect(() => { void refresh(); return () => { seq.current++ } }, [refresh])

  const scope = { ws, keys:snapshot?.keys ?? [], projects:snapshot?.projects ?? [], refresh, notify, loaded:!!snapshot }
  const active = nav.find(n => n.id === page)!
  const open = (next: Page, id = '') => { setPage(next); setFocus(id); setToast(undefined) }
  const close = () => setModal(undefined)
  function add() {
    if (restricted) leave()
    else setModal('connect')
  }
  const aws = !ws.demo && !ws.local
  const status = ws.demo ? 'Simulação local' : error ? 'Cofre indisponível' : pending ? 'Consultando cofre' : ws.local ? 'Armazenamento local' : ws.region
  const alternate = aws && spaces.filter(w => !w.demo).findIndex(w => w.workspace === ws.workspace) % 2 === 1
  return <div className="shell" data-accent={alternate ? 'violet' : 'green'}>
    <aside className="side">
      <Brand/>
      <button className="space-picker" onClick={() => setModal('accounts')} aria-label="Escolher cofre">
        <SpaceIcon ws={ws}/>
        <span className="grow"><strong className="ell">{ws.demo ? 'Exemplos' : spaceTitle(ws)}</strong><small>{account(ws)}</small></span>
        <ChevronDown size={14}/>
      </button>
      <nav aria-label="Menu principal">
        {nav.filter(item => item.id !== 'requests' || !ws.demo).map(({id,label,icon:Icon}) => <button key={id} aria-current={id === page ? 'page' : undefined} onClick={() => open(id)}>
          <Icon size={17}/>{label}
          {id === 'requests' && !!inbox.items?.length && <span className="request-count" aria-hidden="true">{inbox.items.length}</span>}
        </button>)}
      </nav>
      <div className="side-bottom">
        {ws.demo ? <button className="ghost" onClick={add}><Cloud size={16}/> Conectar AWS</button> :
          <button className="ghost" onClick={() => setModal('import')} disabled={!snapshot || !!error}><FileInput size={16}/> Importar .env</button>}
        <button className="ghost" onClick={restricted ? leave : lock}>
          {restricted ? <><ArrowLeft size={16}/> Sair da demonstração</> : <><LockKeyhole size={16}/> Bloquear cofre</>}
        </button>
      </div>
    </aside>
    <div className="workspace">
      <header className="topbar between">
        <div className="row compact"><span className="ell">{spaceTitle(ws)}</span><Trail value={active.label}/></div>
        <div className="row compact">
          <span className="status"><span className={'signal' + (error ? ' problem' : '')}/>{status}</span>
          <button className="icon-button" aria-label="Atualizar dados" title="Atualizar dados" disabled={pending} onClick={() => refresh()}>
            <RefreshCw size={16} className={pending ? 'spin' : ''}/>
          </button>
          <ThemeToggle {...theme}/>
        </div>
      </header>
      <main className="content" key={page}>
        <div className="page">
          {error && <div className="stack">
            <Notice kind="error">{error}</Notice>
            {ws.local && <p className="small">Confira se o chaveiro do sistema está disponível e desbloqueado. O VaultCenter mantém os dados locais criptografados.</p>}
            <div className="row">
              <button className="mini" disabled={pending} onClick={() => refresh()}>Tentar novamente</button>
              {aws && <button className="mini" onClick={() => setModal('login')}>Renovar sessão</button>}
            </div>
          </div>}
          {(snapshot || !error || page === 'audit' || page === 'settings' || page === 'requests') &&
            (page === 'keys' ? <KeyView scope={scope} focusPath={focus} clearFocus={() => setFocus('')} openProject={p => open('projects',projectId(p))} recover={() => setModal('recover')} importEnv={() => setModal('import')}/> :
             page === 'projects' ? <Projects scope={scope} focus={focus} openKey={path => open('keys',path)}/> :
             page === 'requests' ? <Requests scope={scope} inbox={inbox}/> :
             page === 'audit' ? <ActivityLog workspace={ws.workspace} refreshId={refreshId}/> :
             <>
               <div className="heading"><h1>Configurações</h1><small>Conexão e proteção de acesso</small></div>
               <section className="panel settings">
                 <div className="between"><h2 className="row"><SpaceIcon ws={ws}/>{spaceTitle(ws)}</h2><button className="mini" onClick={() => setModal('accounts')}>Trocar cofre</button></div>
                 {ws.demo ? <p>Os exemplos usam um banco local isolado. As alterações ficam no dispositivo e não acessam a AWS.</p> :
                   ws.local ? <p>Os valores ficam criptografados neste computador. O chaveiro do sistema guarda a chave de criptografia. Conectar a AWS cria um cofre separado, sem enviar suas chaves locais.</p> :
                   <dl>{[['Perfil',ws.profile],['Conta AWS',ws.account],['Região',ws.region],['Pasta',ws.prefix],['Chave KMS',ws.kmsKeyId || 'Sem exigência de chave própria']].map(([k,v]) => <div key={k}><dt>{k}</dt><dd><code>{v}</code></dd></div>)}</dl>}
                 <div className="row wrap">
                   <button onClick={add}><Plus size={15}/> Conectar AWS</button>
                   {aws && <button onClick={() => setModal('login')}><RefreshCw size={15}/> Renovar sessão</button>}
                 </div>
               </section>
               {ws.local && <section className="panel settings">
                 <h3 className="row"><Archive size={18}/> Backup e recuperação</h3>
                 <p>Salve uma cópia criptografada das chaves e de todas as versões para recuperar o acesso em outro computador. A recuperação exige um cofre local vazio.</p>
                 <div className="row wrap">
                   <button onClick={() => setModal('backup')} disabled={pending || !snapshot?.keys.length}><Archive size={15}/> Criar backup</button>
                   <button onClick={() => setModal('recover')} disabled={pending || snapshot?.keys.length !== 0}><RotateCcw size={15}/> Recuperar backup</button>
                 </div>
               </section>}
               <section className="panel settings">
                 <h3 className="row"><ShieldCheck size={18}/> Segurança local</h3>
                 <p>A janela bloqueia após cinco minutos sem uso. O terminal e os agentes podem iniciar comandos autorizados até a expiração ou revogação. Revise as permissões em Projetos. O bloqueio não encerra processos em execução nem restringe o acesso direto ao sistema ou à AWS.</p>
                 <p>Ao copiar uma chave, o VaultCenter tenta apagar o valor da área de transferência em 30 segundos. Evite gerenciadores que guardam o histórico de cópias.</p>
               </section>
             </>)}
        </div>
      </main>
    </div>
    {modal === 'accounts' && <Modal title="Escolher cofre" close={close}>
      <div className="stack">
        {spaces.map(item => <button key={item.workspace} className="space-choice" onClick={() => { close(); choose(item) }}>
          <SpaceIcon ws={item}/>
          <span className="grow"><strong>{spaceTitle(item)}</strong><small>{item.demo ? 'Somente exemplos locais' : item.local ? 'Neste dispositivo · Chaveiro do sistema' : account(item) + ' · ' + item.region + ' · ' + item.prefix}</small></span>
          {item.workspace === ws.workspace && <Check size={16}/>}
        </button>)}
        {!spaces.some(w => w.demo) && <button onClick={() => {close();demo()}}><CirclePlay size={16}/> Abrir demonstração</button>}
        <button className="primary" onClick={add}><Plus size={15}/>Conectar AWS</button>
      </div>
    </Modal>}
    {modal === 'import' && snapshot && <ImportForm scope={scope} close={close}/>}
    {ws.local && (modal === 'backup' || modal === 'recover') && <LocalBackup scope={scope} recover={modal === 'recover'} close={close}/>}
    {(modal === 'connect' || modal === 'login') &&
      <Modal title={modal === 'login' ? 'Renovar sessão da AWS' : 'Conectar conta AWS'} close={close} busy={connecting}>
        <Connect current={modal === 'login' ? ws : undefined} close={close} onBusy={setConnecting} done={async w => {
          close()
          if (w.workspace === ws.workspace) await refresh('Sessão verificada.')
          else await connect(w)
        }}/>
      </Modal>}
    {toast && <div role="status" className="toast row">{toast.failed ? <CircleAlert size={16}/> : <Check size={16}/>}<span>{toast.text}</span>
      <button className="icon-button" aria-label="Dispensar aviso" onClick={() => setToast(undefined)}><X size={15}/></button>
    </div>}
  </div>
}

function App() {
  const [dark, setDark] = useState(() => {
    const stored = localStorage.getItem('vaultcenter-theme')
    return stored ? stored === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches
  })
  const [screen, setScreen] = useState<Screen>('loading')
  const [spaces, setSpaces] = useState<Workspace[]>([])
  const [ws, setWorkspace] = useState<Workspace>()
  const [restricted, setRestricted] = useState(true)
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
    if (!primary) throw new Error('Não foi possível localizar o cofre local. Verifique a instalação do VaultCenter.')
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
    void rpc('lock').catch(() => setError('Confira o bloqueio no aplicativo antes de sair.'))
  }
  async function connect(item: Workspace) {
    setSpaces(prev => [...prev.filter(w => w.workspace !== item.workspace), item])
    choose(item)
  }
  const leave = () => { reset('locked'); inspect() }
  if (screen === 'vault' && ws) return <Vault key={ws.workspace} {...{ ws, spaces, choose, theme, demo, lock, connect, leave, restricted }}/>
  return <Gate mode={screen === 'vault' ? 'loading' : screen} demo={demo} theme={theme} error={error} busy={busy} retry={inspect}
    submit={password => run(async () => {
      await rpc(screen === 'setup' ? 'setup' : 'unlock', { password })
      try { await loadAccounts() } catch (err) { reset('error'); throw err }
    })}/>
}

createRoot(document.getElementById('root')!).render(<App/>)
