import { useEffect, useRef, useState, type FormEvent } from 'react'
import { AlertCircle, Check, Clock3, Copy, Eye, FileInput, Folder, History, KeyRound, Link2, LockKeyhole, Plus, RefreshCw, RotateCcw, Search, ShieldCheck } from 'lucide-react'
import { basePath, bindingsFor, destination, keyTitle, projectTitle, rpc, type Key, type Project, type Scope, useTask } from './api'
import { Actions, Empty, Field, Loader, Modal, Notice, PasswordField, readableDate, takePassword } from './ui'
import { ProjectForm } from './projects'

type FormProps = { scope: Scope; close: () => void }
type KeyProps = FormProps & { entry: Key }

function Save({ scope, entry, close, select }: FormProps & { entry?: Key; select: (path: string) => void }) {
  const { ws, refresh, projects } = scope
  const { busy, run, error } = useTask()
  const [path, setPath] = useState(entry?.path || basePath(ws.prefix))
  const consumers = entry ? bindingsFor(projects, entry.path).length : 0
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const input = event.currentTarget.elements.namedItem('secret') as HTMLInputElement | null
    void run(async () => {
      const dest = path.trim()
      if (!dest.startsWith(basePath(ws.prefix)) || dest.endsWith('/')) throw new Error('Escolha um nome dentro da pasta ' + basePath(ws.prefix) + '.')
      const request = rpc<{version:number}>('save', {
        workspace: ws.workspace, path: dest, value: ws.demo ? 'demo' : input?.value, expectedVersion: entry?.version ?? 0,
      })
      if (input) input.value = ''
      const result = await request
      select(dest)
      close()
      await refresh((ws.demo ? 'Simulação salva' : 'Chave salva') + ' na versão ' + result.version + '.')
    })
  }
  return <Modal title={entry ? 'Trocar chave' : 'Nova chave'} close={close} busy={busy}>
    <form className="stack" autoComplete="off" onSubmit={submit}>
      <Field label={ws.local || ws.demo ? 'Caminho no cofre' : 'Caminho no Parameter Store'} hint={ws.demo ? 'Somente dados fictícios nesta demonstração.' : ws.local ? 'Escolha um nome, por exemplo /local/shared/openai.' : destination(ws)}>
        <input data-focus={!entry ? true : undefined} className="mono" required value={path} readOnly={Boolean(entry)} disabled={busy}
          onChange={e => setPath(e.target.value)} spellCheck={false}/>
      </Field>
      {!ws.demo && <Field label={entry ? 'Novo valor' : 'Valor da chave'} hint={ws.local ? 'O valor será criptografado neste dispositivo com a proteção do chaveiro do sistema.' : 'O valor será criptografado na AWS como SecureString.'}>
        <input data-focus={entry ? true : undefined} name="secret" type="password" autoComplete="new-password" required disabled={busy} spellCheck={false}/>
      </Field>}
      {entry && <Notice kind="warning">Uma nova versão será criada. {consumers} vínculo(s) podem precisar de uma nova execução. A troca no cofre não revoga a chave anterior no provedor.</Notice>}
      {error && <Notice kind="error">{error}</Notice>}
      <Actions busy={busy} close={close} label={ws.demo ? 'Criar exemplo' : entry ? 'Salvar nova versão' : 'Criar chave'}/>
    </form>
  </Modal>
}

function Access({ scope, close, entry, copy }: KeyProps & { copy: boolean }) {
  const { run, busy, error } = useTask()
  const [value, setValue] = useState<string | null>(null)
  useEffect(() => {
    if (value == null) return
    const dismiss = () => { setValue(null); close() }
    const timeout = window.setTimeout(dismiss, 15000)
    window.addEventListener('blur', dismiss)
    return () => { clearTimeout(timeout); window.removeEventListener('blur', dismiss) }
  }, [value])
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = event.currentTarget
    void run(async () => {
      const result = await rpc<{ value: string }>(copy ? 'copy' : 'reveal', {
        workspace: scope.ws.workspace, path: entry.path, password: takePassword(form),
      })
      if (copy) {
        scope.notify('Chave copiada. O VaultCenter tentará apagar a cópia em 30 segundos.')
        close()
      } else if (document.hasFocus()) {
        setValue(result.value)
      } else {
        close()
      }
    })
  }
  return <Modal title={copy ? 'Copiar chave' : 'Revelar chave'} busy={busy} close={close}>
    {value != null ? <div className="stack">
      <code className="reveal">{value}</code>
      <p>O valor desaparece após 15 segundos ou ao sair da janela.</p>
      <button onClick={close} className="primary">Ocultar e fechar</button>
    </div> : <form className="stack" autoComplete="off" onSubmit={submit}>
      <p>Confirme sua senha local para acessar <code>{entry.path}</code>.</p>
      <PasswordField busy={busy}/>
      {copy && <Notice>O VaultCenter tentará limpar a área de transferência após 30 segundos. Outros gerenciadores podem reter a chave no histórico.</Notice>}
      {error && <Notice kind="error">{error}</Notice>}
      <Actions busy={busy} close={close} label={copy ? 'Copiar chave' : 'Revelar por 15 s'}/>
    </form>}
  </Modal>
}

function Versions({ scope, entry, close }: KeyProps) {
  const { busy, run, error } = useTask()
  const [items, setItems] = useState<Key[]>([])
  const [target, setTarget] = useState<number>()
  const base = { workspace: scope.ws.workspace, path: entry.path }
  function fetchVersions() {
    void run(async () => setItems((await rpc<Key[]>('history', base)).sort((a,b) => b.version - a.version)))
  }
  useEffect(fetchVersions, [])
  function restore() {
    void run(async () => {
      const result = await rpc<{version:number}>('restore', { ...base, version: target, expectedVersion: entry.version })
      close()
      await scope.refresh('Versão ' + target + ' restaurada como v' + result.version + '. Os aplicativos precisam ser iniciados novamente.')
    })
  }
  return <Modal title="Histórico de versões" busy={busy} close={close}>
    <div className="stack">
      <code>{entry.path}</code>
      {target ? <Notice kind="warning">Restaurar a v{target} cria uma nova versão com o valor antigo. Confira se ela continua válida no provedor.</Notice>
        : <div className="stack">
          {items.map(item => <div className="between" key={item.version}>
            <div className="row"><span className="version">v{item.version}</span><small>{readableDate(item.updated, true)}</small></div>
            {item.version === entry.version ? <span className="current"><Check size={14}/> Atual</span> :
              <button className="mini" onClick={() => setTarget(item.version)} disabled={busy}><RotateCcw size={14}/>Restaurar</button>}
          </div>)}
          {!items.length && !busy && !error && <p>Nenhuma versão disponível para esta chave.</p>}
        </div>}
      {busy && <Loader>{target ? 'Restaurando…' : 'Consultando versões…'}</Loader>}
      {error && <Notice kind="error">{error}</Notice>}
      {target ? <div className="actions">
        <button disabled={busy} onClick={() => setTarget(undefined)}>Voltar</button>
        <button disabled={busy} className="primary" onClick={restore}>Restaurar v{target}</button>
      </div> : error ? <button onClick={fetchVersions} disabled={busy}>Tentar novamente</button> : null}
    </div>
  </Modal>
}

export function KeyView({ scope, openProject, focusPath, clearFocus, recover, importEnv }: {
  scope: Scope; openProject: (project: Project) => void; focusPath: string; clearFocus: () => void
  recover: () => void; importEnv: () => void
}) {
  const { ws, keys, projects, refresh, loaded } = scope
  const [search, setSearch] = useState('')
  const [selected, setSelected] = useState(focusPath)
  const [modal, setModal] = useState<'new'|'rotate'|'versions'|'bind'|'reveal'|'copy'>()
  const { busy, error, run, setError } = useTask()
  const filter = useRef<HTMLInputElement>(null)
  useEffect(() => {
    function focus(e: KeyboardEvent) {
      if (e.key.toLowerCase() === 'k' && (e.ctrlKey || e.metaKey) && !document.querySelector('dialog[open]')) {
        e.preventDefault()
        filter.current?.focus()
      }
    }
    window.addEventListener('keydown', focus)
    return () => window.removeEventListener('keydown', focus)
  }, [])
  useEffect(() => { if (focusPath) { setSelected(focusPath); setSearch(''); clearFocus() } }, [focusPath])
  const visible = keys.filter(item => item.path.toLowerCase().includes(search.trim().toLowerCase()))
  const entry = visible.find(item => item.path === selected) ?? visible[0]
  const links = entry ? bindingsFor(projects, entry.path) : []
  const outdated = links.some(link => link.version && link.version !== entry?.version)
  const close = () => setModal(undefined)
  function choose(path: string) { setSelected(path); setError('') }
  function simulate(project?: Project) {
    if (!ws.demo || !entry) return
    void run(async () => {
      if (project) {
        await rpc('run', { workspace: ws.workspace, project: project.project, env: project.env, command: ['simular'], quiet: true })
        await refresh('Reinício simulado. A versão utilizada foi atualizada.')
      } else {
        await rpc('save', { workspace: ws.workspace, path: entry.path, expectedVersion: entry.version, value: 'demo' })
        await refresh('Nova versão simulada. Nenhuma chave real foi alterada.')
      }
    })
  }
  return <>
    <div className="heading between">
      <div><h1>Chaves</h1><small>{loaded ? keys.length === 1 ? '1 chave no cofre' : keys.length + ' chaves no cofre' : 'Consultando o cofre…'}</small></div>
      {!!keys.length && <button className="primary" disabled={busy || !loaded} onClick={() => setModal('new')}><Plus size={16}/>{ws.demo ? 'Nova chave de exemplo' : 'Nova chave'}</button>}
    </div>
    {error && <Notice kind="error">{error}</Notice>}
    {!loaded ? <div className="empty"><Loader>Buscando metadados das chaves…</Loader></div>
      : !keys.length ? <Empty icon={KeyRound} title="Seu cofre está vazio" action={<>
        <div className="row wrap">
          <button className="primary" onClick={() => setModal('new')}><Plus size={15}/> Criar chave</button>
          {!ws.demo && <button onClick={importEnv}><FileInput size={15}/> Importar arquivo .env</button>}
        </div>
        {ws.local && <button className="link" onClick={recover}><RotateCcw size={14}/> Recuperar backup</button>}
      </>}>
        {ws.local ? 'As chaves ficam criptografadas neste computador. Use a mesma chave em vários projetos sem duplicar o valor.' :
          ws.demo ? 'Crie um exemplo para experimentar.' : 'Só aparecem os parâmetros SecureString da pasta configurada.'}
      </Empty> :
    <div className="split">
      <section className="inventory" aria-label="Chaves do cofre">
        <label className="search"><Search size={16}/><input ref={filter} type="search" placeholder="Buscar chave" aria-label="Buscar chave" autoComplete="off"
          value={search} onChange={e => { setSearch(e.target.value); setError('') }}/>{!search && <kbd>⌘/Ctrl K</kbd>}</label>
        <div className="inventory-list">
          {visible.map(item => <button key={item.path} onClick={() => choose(item.path)} aria-pressed={entry?.path === item.path} title={item.path}>
            <KeyRound size={16}/><span className="grow"><strong className="ell">{keyTitle(item.path)}</strong><code>{item.path}</code></span>
          </button>)}
        </div>
      </section>
      {!entry ? <Empty icon={Search} title="Nenhuma chave encontrada" action={<button onClick={() => setSearch('')}>Limpar busca</button>}>Tente outra parte do nome ou do caminho.</Empty> :
      <section className="detail" aria-label="Detalhes da chave">
        <div className="key-head">
          <span className="symbol"><KeyRound size={22}/></span>
          <div className="grow">
            <div className="row compact wrap"><h2>{keyTitle(entry.path)}</h2><span className="version">v{entry.version}</span></div>
            <code>{entry.path}</code>
          </div>
          <button disabled={busy} className="primary" onClick={() => ws.demo ? simulate() : setModal('rotate')}><RefreshCw size={15} className={busy ? 'spin' : ''}/>{ws.demo ? 'Simular troca' : 'Trocar chave'}</button>
        </div>
        <div className="secure-bar">
          <LockKeyhole size={15}/><span className="masked" aria-label="Valor oculto">••••••••••••</span>
          {!ws.demo && <>
            <button className="icon-button" title="Revelar chave" aria-label="Revelar chave" onClick={() => setModal('reveal')}><Eye size={16}/></button>
            <button className="icon-button" title="Copiar chave" aria-label="Copiar chave" onClick={() => setModal('copy')}><Copy size={16}/></button>
          </>}
          <button className="ghost" onClick={() => setModal('versions')}><History size={15}/> Histórico</button>
        </div>
        <div className="between row wrap updated">
          <small className="row compact"><ShieldCheck size={14}/>{ws.demo ? 'Valor simulado' : ws.local ? 'Criptografada neste dispositivo' : 'SecureString'}</small>
          <small className="row compact"><Clock3 size={13}/>{readableDate(entry.updated, true)}</small>
        </div>
        {entry.updated > 0 && Date.now()/1000 - entry.updated > 90 * 86400 && <Notice kind="warning">Última alteração em {readableDate(entry.updated)}. Sugerimos revisar após 90 dias. A validade depende do provedor.</Notice>}
        <div className="between subheading">
          <h3>Aplicativos vinculados</h3>
          <button className="link" onClick={() => setModal('bind')}><Link2 size={14}/> Vincular</button>
        </div>
        {!!links.length && <div className="tree">
          {links.map(({ project, version, name }) => <div className="branch" key={project.project + ':' + project.env + ':' + name}>
            <div className="grow"><strong>{projectTitle(project, ws.demo)} <small>· {project.env}</small></strong><code>{name}</code></div>
            <span className={version && version !== entry.version ? 'stale' : version ? 'current' : 'muted'}>{version ? 'v' + version + (version !== entry.version ? ' · anterior' : ' · atual') : 'Sem uso'}</span>
            {ws.demo ? <button className="mini" onClick={() => simulate(project)} disabled={busy || version === entry.version}>{version ? 'Reiniciar' : 'Simular'}</button>
              : <button className="icon-button" title="Abrir projeto" aria-label={'Abrir projeto ' + project.project} onClick={() => openProject(project)}><Folder size={16}/></button>}
          </div>)}
        </div>}
        {!links.length ? <p className="small">Vincule um projeto para usar esta chave em uma variável de ambiente.</p>
          : <small className={'row guidance' + (outdated ? ' stale' : '')}>{outdated ? <AlertCircle size={15}/> : <Check size={15}/>}
            {outdated ? 'A última execução de um ou mais apps usou outra versão.' : 'Versões da última execução pelo VaultCenter.'}
          </small>}
      </section>}
    </div>}
    {modal === 'new' && <Save scope={scope} close={close} select={p => { setSearch(''); choose(p) }}/>}
    {entry && modal === 'rotate' && <Save scope={scope} entry={entry} close={close} select={choose}/>}
    {entry && modal === 'versions' && <Versions scope={scope} entry={entry} close={close}/>}
    {entry && modal === 'bind' && <ProjectForm scope={scope} close={close} keyPath={entry.path}/>}
    {entry && (modal === 'copy' || modal === 'reveal') && <Access scope={scope} entry={entry} copy={modal === 'copy'} close={close}/>}
  </>
}
