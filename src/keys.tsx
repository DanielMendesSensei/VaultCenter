import { t } from './i18n'
import { useEffect, useRef, useState, type FormEvent } from 'react'
import { AlertCircle, Check, Clock3, Copy, Eye, FileInput, Folder, History, KeyRound, Link2, LockKeyhole, Plus, RefreshCw, RotateCcw, Search, ShieldCheck } from 'lucide-react'
import { basePath, bindingsFor, destination, keyTitle, projectTitle, rpc, type Key, type Project, type Scope, useTask } from './api'
import { Actions, Empty, Field, Loader, Modal, Notice, PasswordField, readableDate, takePassword } from './ui'
import { ProjectForm } from './projects'
import { RotationBadge, RotationModal, RotationStrip, useRotations } from './rotation'

type FormProps = { scope: Scope; close: () => void }
type KeyProps = FormProps & { entry: Key }
type KeyDialog = { kind: 'new' } | { kind: 'rotate'|'versions'|'bind'|'reveal'|'copy'|'policy'; entry: Key }

const managed = (scope: Scope, path: string) => !!scope.ws.local && path.startsWith('/local/managed/openai/')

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
      if (managed(scope, dest)) throw new Error(t('Gerencie esta rotação pelo terminal com {command}.', {command:'vaultcenter-rotate'}))
      if (!dest.startsWith(basePath(ws.prefix)) || dest.endsWith('/')) throw new Error(t('Escolha um nome dentro da pasta {path}.', {path:basePath(ws.prefix)}))
      const request = rpc<{version:number}>('save', {
        workspace: ws.workspace, path: dest, value: ws.demo ? 'demo' : input?.value, expectedVersion: entry?.version ?? 0,
      })
      if (input) input.value = ''
      const result = await request
      select(dest)
      close()
      await refresh(ws.demo ? t('Simulação salva na versão {version}.', {version:result.version}) : t('Chave salva na versão {version}.', {version:result.version}))
    })
  }
  return <Modal title={entry ? t('Trocar chave') : t('Nova chave')} close={close} busy={busy}>
    <form className="stack" autoComplete="off" onSubmit={submit}>
      <Field label={ws.local || ws.demo ? t('Caminho no cofre') : t('Caminho no Parameter Store')} hint={ws.demo ? t('Somente dados fictícios nesta demonstração.') : ws.local ? t('Escolha um nome, por exemplo /local/shared/openai.') : destination(ws)}>
        <input data-focus={!entry ? true : undefined} className="mono" required value={path} readOnly={Boolean(entry)} disabled={busy}
          onChange={e => setPath(e.target.value)} spellCheck={false}/>
      </Field>
      {!ws.demo && <Field label={entry ? t('Novo valor') : t('Valor da chave')} hint={ws.local ? t('O valor será criptografado neste dispositivo com a proteção do chaveiro do sistema.') : t('O valor será criptografado na AWS como SecureString.')}>
        <input data-focus={entry ? true : undefined} name="secret" type="password" autoComplete="new-password" required disabled={busy} spellCheck={false}/>
      </Field>}
      {entry && <Notice kind="warning">{t('Uma nova versão será criada. {count} vínculo(s) podem precisar de uma nova execução. A troca no cofre não revoga a chave anterior no provedor.', {count:consumers})}</Notice>}
      {error && <Notice kind="error">{error}</Notice>}
      <Actions busy={busy} close={close} label={ws.demo ? t('Criar exemplo') : entry ? t('Salvar nova versão') : t('Criar chave')}/>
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
        scope.notify(t('Chave copiada. O VaultCenter tentará apagar a cópia em 30 segundos.'))
        close()
      } else if (document.hasFocus()) {
        setValue(result.value)
      } else {
        close()
      }
    })
  }
  return <Modal title={copy ? t('Copiar chave') : t('Revelar chave')} busy={busy} close={close}>
    {value != null ? <div className="stack">
      <code className="reveal">{value}</code>
      <p>{t('O valor desaparece após 15 segundos ou ao sair da janela.')}</p>
      <button onClick={close} className="primary">{t('Ocultar e fechar')}</button>
    </div> : <form className="stack" autoComplete="off" onSubmit={submit}>
      <p>{t('Confirme sua senha local para acessar {path}.', {path:entry.path})}</p>
      <PasswordField busy={busy}/>
      {copy && <Notice>{t('O VaultCenter tentará limpar a área de transferência após 30 segundos. Outros gerenciadores podem reter a chave no histórico.')}</Notice>}
      {error && <Notice kind="error">{error}</Notice>}
      <Actions busy={busy} close={close} label={copy ? t('Copiar chave') : t('Revelar por 15 s')}/>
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
    if (target == null) return
    void run(async () => {
      const result = await rpc<{version:number}>('restore', { ...base, version: target, expectedVersion: entry.version })
      close()
      await scope.refresh(t('Versão {old} restaurada como v{version}. Os aplicativos precisam ser iniciados novamente.', {old:target, version:result.version}))
    })
  }
  return <Modal title={t('Histórico de versões')} busy={busy} close={close}>
    <div className="stack">
      <code>{entry.path}</code>
      {target ? <Notice kind="warning">{t('Restaurar a v{version} cria uma nova versão com o valor antigo. Confira se ela continua válida no provedor.', {version:target})}</Notice>
        : <div className="stack">
          {items.map(item => <div className="between" key={item.version}>
            <div className="row"><span className="version">v{item.version}</span><small>{readableDate(item.updated, true)}</small></div>
            {item.version === entry.version ? <span className="current"><Check size={14}/> {t('Atual')}</span> : managed(scope, entry.path) ? null :
              <button className="mini" onClick={() => setTarget(item.version)} disabled={busy}><RotateCcw size={14}/>{t('Restaurar')}</button>}
          </div>)}
          {!items.length && !busy && !error && <p>{t('Nenhuma versão disponível para esta chave.')}</p>}
        </div>}
      {busy && <Loader>{target ? t('Restaurando…') : t('Consultando versões…')}</Loader>}
      {error && <Notice kind="error">{error}</Notice>}
      {target ? <div className="actions">
        <button disabled={busy} onClick={() => setTarget(undefined)}>{t('Voltar')}</button>
        <button disabled={busy} className="primary" onClick={restore}>{t('Restaurar v{version}', {version:target})}</button>
      </div> : error ? <button onClick={fetchVersions} disabled={busy}>{t('Tentar novamente')}</button> : null}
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
  const [alertsOnly, setAlertsOnly] = useState(false)
  const {rows, failed} = useRotations(scope)
  // A scheduler tick can remove the selected row from the filtered list.
  // Keep each open operation bound to the key and version the user chose.
  const [modal, setModal] = useState<KeyDialog>()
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
  useEffect(() => { if (focusPath) { setSelected(focusPath); setSearch(''); setAlertsOnly(false); clearFocus() } }, [focusPath])
  const alerts = new Set(keys.filter(key => {
    const row = rows?.get(key.path)
    return row && (row.status !== 'ok' || row.pendingRevocation)
  }).map(key => key.path))
  const filtered = alertsOnly && !!alerts.size
  const visible = keys.filter(item => (!filtered || alerts.has(item.path)) && item.path.toLowerCase().includes(search.trim().toLowerCase()))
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
        await refresh(t('Reinício simulado. A versão utilizada foi atualizada.'))
      } else {
        await rpc('save', { workspace: ws.workspace, path: entry.path, expectedVersion: entry.version, value: 'demo' })
        await refresh(t('Nova versão simulada. Nenhuma chave real foi alterada.'))
      }
    })
  }
  return <>
    <div className="heading between">
      <div><h1>{t('Chaves')}</h1><small>{loaded ? keys.length === 1 ? t('1 chave no cofre') : t('{count} chaves no cofre', {count:keys.length}) : t('Consultando o cofre…')}</small></div>
      {!!keys.length && <div className="row">
        {!!alerts.size && <button className="rotation-filter" aria-pressed={filtered} onClick={()=>setAlertsOnly(!filtered)}>
          <AlertCircle size={15}/>{t('Alertas de rotação')} · {alerts.size}</button>}
        <button className="primary" disabled={busy || !loaded} onClick={() => setModal({kind:'new'})}><Plus size={16}/>{ws.demo ? t('Nova chave de exemplo') : t('Nova chave')}</button>
      </div>}
    </div>
    {error && <Notice kind="error">{error}</Notice>}
    {!loaded ? <div className="empty"><Loader>{t('Buscando metadados das chaves…')}</Loader></div>
      : !keys.length ? <Empty icon={KeyRound} title={t('Seu cofre está vazio')} action={<>
        <div className="row wrap">
          <button className="primary" onClick={() => setModal({kind:'new'})}><Plus size={15}/> {t('Criar chave')}</button>
          {!ws.demo && <button onClick={importEnv}><FileInput size={15}/> {t('Importar arquivo .env')}</button>}
        </div>
        {ws.local && <button className="link" onClick={recover}><RotateCcw size={14}/> {t('Recuperar backup')}</button>}
      </>}>
        {ws.local ? t('As chaves ficam criptografadas neste computador. Use a mesma chave em vários projetos sem duplicar o valor.') :
          ws.demo ? t('Crie um exemplo para experimentar.') : t('Só aparecem os parâmetros SecureString da pasta configurada.')}
      </Empty> :
    <div className="split">
      <section className="inventory" aria-label={t('Chaves do cofre')}>
        <label className="search"><Search size={16}/><input ref={filter} type="search" placeholder={t('Buscar chave')} aria-label={t('Buscar chave')} autoComplete="off"
          value={search} onChange={e => { setSearch(e.target.value); setError('') }}/>{!search && <kbd>⌘/Ctrl K</kbd>}</label>
        <div className="inventory-list">
          {visible.map(item => <button key={item.path} onClick={() => choose(item.path)} aria-pressed={entry?.path === item.path} title={item.path}>
            <KeyRound size={16}/><span className="grow"><strong className="ell">{keyTitle(item.path)}</strong><code>{item.path}</code><RotationBadge row={rows?.get(item.path)}/></span>
          </button>)}
        </div>
      </section>
      {!entry ? <Empty icon={Search} title={t('Nenhuma chave encontrada')} action={<button onClick={() => setSearch('')}>{t('Limpar busca')}</button>}>{t('Tente outra parte do nome ou do caminho.')}</Empty> :
      <section className="detail" aria-label={t('Detalhes da chave')}>
        <div className="key-head">
          <span className="symbol"><KeyRound size={22}/></span>
          <div className="grow">
            <div className="row compact wrap"><h2>{keyTitle(entry.path)}</h2><span className="version">v{entry.version}</span></div>
            <code>{entry.path}</code>
          </div>
          {!managed(scope, entry.path) && <button disabled={busy} className="primary" onClick={() => ws.demo ? simulate() : setModal({kind:'rotate',entry})}><RefreshCw size={15} className={busy ? 'spin' : ''}/>{ws.demo ? t('Simular troca') : t('Trocar chave')}</button>}
        </div>
        <div className="secure-bar">
          <LockKeyhole size={15}/><span className="masked" aria-label={t('Valor oculto')}>••••••••••••</span>
          {!ws.demo && <>
            <button className="icon-button" title={t('Revelar chave')} aria-label={t('Revelar chave')} onClick={() => setModal({kind:'reveal',entry})}><Eye size={16}/></button>
            <button className="icon-button" title={t('Copiar chave')} aria-label={t('Copiar chave')} onClick={() => setModal({kind:'copy',entry})}><Copy size={16}/></button>
          </>}
          <button className="ghost" onClick={() => setModal({kind:'versions',entry})}><History size={15}/> {t('Histórico')}</button>
        </div>
        <div className="between row wrap updated">
          <small className="row compact"><ShieldCheck size={14}/>{ws.demo ? t('Valor simulado') : ws.local ? t('Criptografada neste dispositivo') : 'SecureString'}</small>
          <small className="row compact"><Clock3 size={13}/>{readableDate(entry.updated, true)}</small>
        </div>
        {ws.local && !ws.demo && <RotationStrip entry={entry} row={rows?.get(entry.path)} failed={failed || !!rows && !rows.has(entry.path)}
          open={()=>setModal({kind:'policy',entry})} refresh={()=>void refresh()}/>}
        {!ws.local && entry.updated > 0 && Date.now()/1000 - entry.updated > 90 * 86400 && <Notice kind="warning">{t('Última alteração em {date}. Sugerimos revisar após 90 dias. A validade depende do provedor.', {date:readableDate(entry.updated)})}</Notice>}
        <div className="between subheading">
          <h3>{t('Aplicativos vinculados')}</h3>
          <button className="link" onClick={() => setModal({kind:'bind',entry})}><Link2 size={14}/> {t('Vincular')}</button>
        </div>
        {!!links.length && <div className="tree">
          {links.map(({ project, version, name }) => <div className="branch" key={project.project + ':' + project.env + ':' + name}>
            <div className="grow"><strong>{projectTitle(project, ws.demo)} <small>· {project.env}</small></strong><code>{name}</code></div>
            <span className={version && version !== entry.version ? 'stale' : version ? 'current' : 'muted'}>{version ? (version !== entry.version ? t('v{version} · anterior', {version}) : t('v{version} · atual', {version})) : t('Sem uso')}</span>
            {ws.demo ? <button className="mini" onClick={() => simulate(project)} disabled={busy || version === entry.version}>{version ? t('Reiniciar') : t('Simular')}</button>
              : <button className="icon-button" title={t('Abrir projeto')} aria-label={t('Abrir projeto {project}', {project:project.project})} onClick={() => openProject(project)}><Folder size={16}/></button>}
          </div>)}
        </div>}
        {!links.length ? <p className="small">{t('Vincule um projeto para usar esta chave em uma variável de ambiente.')}</p>
          : <small className={'row guidance' + (outdated ? ' stale' : '')}>{outdated ? <AlertCircle size={15}/> : <Check size={15}/>}
            {outdated ? t('A última execução de um ou mais apps usou outra versão.') : t('Versões da última execução pelo VaultCenter.')}
          </small>}
      </section>}
    </div>}
    {modal?.kind === 'policy' && <RotationModal scope={scope} entry={modal.entry} close={close}/>}
    {modal?.kind === 'new' && <Save scope={scope} close={close} select={p => { setSearch(''); setAlertsOnly(false); choose(p) }}/>}
    {modal?.kind === 'rotate' && <Save scope={scope} entry={modal.entry} close={close} select={choose}/>}
    {modal?.kind === 'versions' && <Versions scope={scope} entry={modal.entry} close={close}/>}
    {modal?.kind === 'bind' && <ProjectForm scope={scope} close={close} keyPath={modal.entry.path}/>}
    {(modal?.kind === 'copy' || modal?.kind === 'reveal') && <Access scope={scope} entry={modal.entry} copy={modal.kind === 'copy'} close={close}/>}
  </>
}
