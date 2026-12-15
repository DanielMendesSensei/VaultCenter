import { t } from './i18n'
import { useEffect, useState, type FormEvent } from 'react'
import { ClipboardCheck, Download, FileInput, Folder, FolderOpen, GitCompareArrows, Link2, Minus, Pencil, Play, Plus, ShieldCheck, ShieldOff, Terminal, Trash2 } from 'lucide-react'
import { basePath, destination, envPattern, idPattern, projectId, projectTitle, rpc, type EnvItem, type Project, type Scope, useTask } from './api'
import { Actions, Empty, Field, Loader, Modal, Notice, PasswordField, readableDate, takePassword } from './ui'

type ProjectProps = { scope: Scope; close: () => void; project?: Project }
type Mapping = { name: string; path: string }
const mappings = (p?: Project) => Object.entries(p?.bindings ?? {}).map(([name, path]) => ({ name, path }))

function Directory({ value, setValue, disabled }: { value: string; setValue: (path: string) => void; disabled: boolean }) {
  const { run, busy, error } = useTask()
  return <Field label={t('Pasta do projeto')}>
    <div className="row">
      <input value={value} onChange={e => setValue(e.target.value)} className="mono" spellCheck={false} required disabled={disabled || busy}/>
      <button type="button" disabled={disabled || busy} onClick={() => run(async () => {
        const dir = await rpc<string | null>('chooseDir')
        if (dir) setValue(dir)
      })}><FolderOpen size={15}/> {t('Escolher')}</button>
    </div>
    {error && <span role="alert">{error}</span>}
  </Field>
}

function Identity({ project, env, dir, setProject, setEnv, setDir, frozen, demo }: {
  project: string; env: string; dir: string; setProject: (p: string) => void; setEnv: (e: string) => void; setDir: (d: string) => void
  frozen: boolean; demo: boolean
}) {
  return <>
    <div className="pair">
      <Field label={t('Projeto')}><input data-focus value={project} onChange={e => setProject(e.target.value)} required pattern={idPattern} disabled={frozen} placeholder={t('meu-app')}/></Field>
      <Field label={t('Ambiente')}><input value={env} onChange={e => setEnv(e.target.value)} required pattern={idPattern} disabled={frozen} placeholder="dev"/></Field>
    </div>
    {demo ? <small>{t('Pasta simulada')} <code>/demo/{project}</code></small> : <Directory value={dir} setValue={setDir} disabled={frozen}/>}
  </>
}

export function ProjectForm({ scope, close, project: initial, keyPath }: ProjectProps & { keyPath?: string }) {
  const { ws, projects, keys, refresh } = scope
  const { run, busy, error } = useTask()
  const [target, setTarget] = useState(initial)
  const [project, setProject] = useState(initial?.project || '')
  const [env, setEnv] = useState(initial?.env || 'dev')
  const [dir, setDir] = useState(initial?.dir || '')
  const [rows, setRows] = useState<Mapping[]>(initial ? mappings(initial) : keyPath ? [{name:'', path:keyPath}] : [])
  function changeTarget(id: string) {
    const found = projects.find(p => projectId(p) === id)
    setTarget(found)
    setProject(found?.project || '')
    setEnv(found?.env || 'dev')
    setDir(found?.dir || '')
    setRows([...mappings(found), { name: '', path: keyPath! }])
  }
  function update(index: number, patch: Partial<Mapping>) {
    setRows(rows.map((row, i) => i === index ? {...row, ...patch} : row))
  }
  function submit(e: FormEvent) {
    e.preventDefault()
    void run(async () => {
      if (!target && projects.some(p => p.project === project && p.env === env)) throw new Error(t('Esse projeto e ambiente já existem. Selecione o cadastro existente para editar os vínculos.'))
      if (new Set(rows.map(row => row.name)).size !== rows.length) throw new Error(t('Cada variável deve aparecer apenas uma vez por ambiente.'))
      const saved = await rpc<Project>('bind', { workspace:ws.workspace, project, env, dir:ws.demo ? '/demo/' + project : dir, bindings:Object.fromEntries(rows.map(r => [r.name, r.path])) })
      if (ws.demo) await rpc('approve', {workspace:'demo',project,env,command:['simular'],revision:saved.revision,dir:saved.dir,bindings:saved.bindings,ttlMinutes:60})
      close()
      await refresh(t('Vínculos de {project} salvos para {env}.', {project, env}))
    })
  }
  return <Modal title={keyPath ? t('Vincular chave') : initial ? t('Editar vínculos') : t('Novo projeto')} wide close={close} busy={busy}>
    <form className="stack" onSubmit={submit}>
      {keyPath && <><code>{keyPath}</code><Field label={t('Destino')}><select value={target ? projectId(target) : ''} onChange={e => changeTarget(e.target.value)}>
        <option value="">{t('Novo projeto ou ambiente')}</option>
        {projects.map(p => <option key={projectId(p)} value={projectId(p)}>{projectTitle(p, ws.demo)} · {p.env}</option>)}
      </select></Field></>}
      <Identity {...{project, env, dir, setProject, setEnv, setDir, frozen:!!target, demo:ws.demo}}/>
      <div className="between"><h3>{t('Variáveis de ambiente')}</h3>
        <button type="button" className="mini" disabled={!keys.length} onClick={() => setRows([...rows, { name: '', path: keyPath || '' }])}><Plus size={14}/> {t('Adicionar variável')}</button>
      </div>
      {rows.map((r, index) => <div className="mapping" key={index}>
        <input className="mono" aria-label={t('Variável {index}', {index:index+1})} value={r.name} placeholder="API_KEY" required pattern={envPattern} spellCheck={false}
          onChange={e => update(index, {name:e.target.value})}/>
        <select className="mono" aria-label={t('Chave {index}', {index:index+1})} required value={r.path} onChange={e => update(index, {path:e.target.value})}>
          <option value="">{t('Escolha uma chave')}</option>
          {r.path && !keys.some(k => k.path === r.path) && <option value={r.path}>{t('{path} (indisponível)', {path:r.path})}</option>}
          {keys.map(k => <option key={k.path}>{k.path}</option>)}
        </select>
        <button type="button" className="icon-button danger" onClick={() => setRows(rows.filter((_,i) => index !== i))} title={t('Remover vínculo')} aria-label={t('Remover vínculo {index}', {index:index+1})}><Trash2 size={15}/></button>
      </div>)}
      {!rows.length && <p>{t('Você pode salvar o projeto agora e vincular as chaves depois.')}</p>}
      {target && !ws.demo && <Notice>{t('Ao alterar os vínculos, os comandos precisam de nova autorização. Remover um vínculo mantém a chave no cofre.')}</Notice>}
      {error && <Notice kind="error">{error}</Notice>}
      <Actions busy={busy} close={close} label={target ? t('Salvar vínculos') : t('Criar projeto')}/>
    </form>
  </Modal>
}

export function ImportForm({ scope, project: p, close }: ProjectProps) {
  const { ws, projects, keys, refresh } = scope
  const { busy, error, run, setError } = useTask()
  const [project, setProject] = useState(p?.project ?? '')
  const [dir, setDir] = useState(p?.dir ?? '')
  const [env, setEnv] = useState(p?.env ?? 'dev')
  const [target, setTarget] = useState(p)
  const [file, setFile] = useState('')
  const [items, setItems] = useState<EnvItem[]>([])
  const [bindings, setBindings] = useState<Map<string,string>>(new Map())
  const [ready, setReady] = useState(false)
  const pathFor = (name: string) => target?.bindings[name] ?? (basePath(ws.prefix) + project + '/' + env + '/' + name.toLowerCase())
  function pickTarget(id: string) {
    const t = projects.find(x => projectId(x) === id)
    setTarget(t)
    setProject(t?.project ?? '')
    setEnv(t?.env ?? 'dev')
    setDir(t?.dir ?? '')
    setFile('')
    setError('')
  }
  function chooseFile() {
    void run(async () => {
      const choice = await rpc<string | null>('chooseFile')
      if (choice) setFile(choice)
    })
  }
  function submit(e: FormEvent) {
    e.preventDefault()
    void run(async () => {
      if (!target && projects.some(x => projectId(x) === projectId({project,env}))) throw new Error(t('Selecione o projeto existente na lista para preservar os vínculos atuais.'))
      if (!ready) {
        const result = await rpc<EnvItem[]>('preview', { workspace:ws.workspace, file })
        setBindings(new Map())
        setItems(result)
        setReady(true)
      } else {
        const result = await rpc<{imported:number}>('import', { workspace:ws.workspace, project, dir, env, file, bindings:Object.fromEntries(bindings) })
        close()
        await refresh(t('{count} variável(is) importada(s). O arquivo de origem foi preservado.', {count:result.imported}))
      }
    })
  }
  function update(name: string, path?: string) {
    setBindings(prev => {
      const next = new Map(prev)
      if (path === undefined) next.delete(name)
      else next.set(name, path)
      return next
    })
  }
  return <Modal title={ready ? t('Revisar importação') : t('Importar .env')} close={close} busy={busy} wide>
    <form className="stack" onSubmit={submit}>
      {!ready ? <>
        <p>{t('Escolha um arquivo dentro da pasta do projeto. A prévia mostra os nomes das variáveis e aponta valores repetidos.')}</p>
        <Field label={t('Destino')}><select value={target ? projectId(target) : ''} onChange={e => pickTarget(e.target.value)}>
          <option value="">{t('Novo projeto ou ambiente')}</option>
          {projects.map(x => <option key={projectId(x)} value={projectId(x)}>{x.project} · {x.env}</option>)}
        </select></Field>
        <Identity {...{project, env, dir, setProject, setEnv, setDir, frozen:!!target, demo:false}}/>
        <div className="stack"><strong className="small">{t('Arquivo de origem')}</strong>
          <div className="row"><input className="mono" aria-label={t('Arquivo .env')} value={file} onChange={e => setFile(e.target.value)} required spellCheck={false}/>
            <button type="button" disabled={busy} onClick={chooseFile}><FileInput size={15}/> {t('Escolher')}</button>
          </div>
        </div>
      </> : <>
        <div><strong>{project} · {env}</strong><p><code>{file}</code></p></div>
        <Notice>{t('{destination}. Apenas as variáveis marcadas serão gravadas. Uma chave existente só será vinculada se o valor coincidir.', {destination:destination(ws)})}</Notice>
        {!items.length && <p>{t('Nenhuma variável reconhecida. Revise o arquivo e tente novamente.')}</p>}
        <datalist id="targets">{keys.map(k => <option key={k.path} value={k.path}/>)}</datalist>
        {items.map(item => {
          const duplicate = item.duplicateOf
          return <div className="import-item" key={item.name}>
            <label className="check">
              <input type="checkbox" checked={bindings.has(item.name)} onChange={e => update(item.name,e.target.checked ? pathFor(item.name) : undefined)}/>
              <span><code>{item.name}</code>{item.sensitive && <small> {t('· sensível')}</small>}{duplicate && <small> {t('· mesmo valor de {name}', {name:duplicate})}</small>}</span>
            </label>
            {bindings.has(item.name) && <>
              <input aria-label={t('Destino de {name}', {name:item.name})} className="mono" list="targets" required value={bindings.get(item.name)}
                readOnly={target != null && Object.hasOwn(target.bindings, item.name)}
                onChange={e => update(item.name, e.target.value)} spellCheck={false}/>
              {duplicate && bindings.get(duplicate) && !target?.bindings[item.name] && <button type="button" className="link" onClick={() => update(item.name, bindings.get(duplicate))}>{t('Usar o caminho de {name}', {name:duplicate})}</button>}
            </>}
          </div>
        })}
      </>}
      {error && <Notice kind="error">{error}</Notice>}
      <Actions close={close} busy={busy} label={ready ? t('Importar seleção ({count})', {count:bindings.size}) : t('Ver prévia')} disabled={ready && !bindings.size}>
        {ready && <button type="button" disabled={busy} onClick={() => { setReady(false); setError('') }}>{t('Voltar')}</button>}
      </Actions>
    </form>
  </Modal>
}

function CommandForm({ project: p, scope, close }: Required<ProjectProps>) {
  const { busy, error, run } = useTask()
  const [program, setProgram] = useState('')
  const [args, setArgs] = useState<string[]>([])
  const [reviewed, setReviewed] = useState(false)
  const [ttlMinutes, setTtlMinutes] = useState(60)
  const command = [program.trim(), ...args]
  function submit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault()
    const form = e.currentTarget
    void run(async () => {
      if (!reviewed) return
      await rpc('approve', {
        workspace:scope.ws.workspace, project:p.project, env:p.env, command, ttlMinutes,
        revision:p.revision, dir:p.dir, bindings:p.bindings, password:takePassword(form)
      })
      close()
      await scope.refresh(t('Comando autorizado por {minutes} min.', {minutes:ttlMinutes}))
    })
  }
  return <Modal title={t('Autorizar comando')} close={close} busy={busy} wide>
    <form className="stack grant-form" onSubmit={submit} autoComplete="off">
      <p><strong>{p.project} · {p.env}</strong> · {destination(scope.ws)}</p>
      <div className="pair">
        <Field label={t('Executável')}>
          <input data-focus className="mono" value={program} required placeholder="pnpm" onChange={e => { setProgram(e.target.value); setReviewed(false) }}/>
        </Field>
        <Field label={t('Validade em minutos (1 a 1.440)')}>
          <input type="number" min={1} max={1440} step={1} required value={ttlMinutes || ''} onChange={e => {setTtlMinutes(Number(e.target.value));setReviewed(false)}}/>
        </Field>
      </div>
      {args.map((arg,i) => <div className="row" key={i}>
        <input className="mono" aria-label={t('Argumento {index}', {index:i+1})} value={arg} required placeholder="dev" onChange={e => {
          setArgs(args.map((a,j) => j===i ? e.target.value : a))
          setReviewed(false)
        }}/>
        <button type="button" className="icon-button" aria-label={t('Remover argumento')} onClick={() => { setArgs(args.filter((_,j) => j !== i)); setReviewed(false) }}><Minus size={16}/></button>
      </div>)}
      <div className="between wrap">
        <button type="button" className="mini" onClick={() => { setArgs([...args, '']); setReviewed(false) }}><Plus size={15}/> {t('Adicionar argumento')}</button>
        <small>{t('Nunca coloque segredos nos argumentos.')}</small>
      </div>
      <div className="inset grant-scope">
        <strong className="small">{t('Variáveis autorizadas')}</strong>
        {Object.entries(p.bindings).map(([name,path]) => <code key={name}>{name} → {path}</code>)}
        {!Object.keys(p.bindings).length && <small>{t('Nenhuma variável vinculada.')}</small>}
      </div>
      <Notice kind="warning">{t('Mesmo com a janela bloqueada, o terminal e os agentes poderão executar este comando até a autorização expirar ou ser revogada. O programa e os processos filhos podem transmitir os valores.')}</Notice>
      <div className="pair grant-auth">
        <label className="check"><input type="checkbox" checked={reviewed} onChange={e => setReviewed(e.target.checked)}/>{t('Confio neste programa e no código da pasta {path}.', {path:p.dir})}</label>
        <PasswordField busy={busy}/>
      </div>
      {error && <Notice kind="error">{error}</Notice>}
      <Actions busy={busy} disabled={!program.trim() || !reviewed} label={t('Autorizar')} close={close}/>
    </form>
  </Modal>
}

function ExportForm({project:p,scope,close}: Required<ProjectProps>) {
  const { busy, run, error } = useTask()
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = event.currentTarget
    void run(async () => {
      const password = takePassword(form)
      const file = await rpc<string | null>('chooseExport', {dir:p.dir})
      if (!file) return
      const {count} = await rpc<{count:number}>('export', {
        workspace:scope.ws.workspace, project:p.project, env:p.env, revision:p.revision,
        dir:p.dir, bindings:p.bindings, file, password
      })
      close()
      scope.notify(t('{count} variável(is) exportada(s) em texto simples. Mantenha o arquivo fora do Git.', {count}))
    })
  }
  return <Modal title={t('Exportar .env')} close={close} busy={busy}>
    <form className="stack" autoComplete="off" onSubmit={submit}>
      <p><strong>{p.project} · {p.env}</strong> · {destination(scope.ws)}</p>
      <Notice kind="warning">{t('O novo arquivo vai conter as chaves em texto simples. Qualquer programa com acesso ao arquivo poderá ler os valores. Mantenha-o fora do Git e de pastas sincronizadas.')}</Notice>
      <PasswordField busy={busy}/>
      {error && <Notice kind="error">{error}</Notice>}
      <Actions busy={busy} close={close} label={t('Escolher destino')}/>
    </form>
  </Modal>
}

function Compare({scope,close}: ProjectProps) {
  const { busy, run, error } = useTask()
  const [groups,setGroups] = useState<string[][]>()
  const { ws, projects } = scope
  const count = new Set(projects.flatMap(p => Object.values(p.bindings))).size
  function check(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = event.currentTarget
    void run(async () => setGroups((await rpc<{groups:string[][]}>('compare',{
      workspace:ws.workspace, ...(!ws.demo ? {password:takePassword(form)} : {})
    })).groups))
  }
  return <Modal title={t('Comparar chaves')} close={close} busy={busy}>
    <form className="stack" onSubmit={check} autoComplete="off">
      <p>{ws.demo ? t('Simulação com dados fictícios.') : destination(ws) + '.'} {t('A comparação lê até 60 chaves vinculadas em memória e exibe apenas os caminhos com valores idênticos. Nenhuma chave será alterada.')}</p>
      {count < 2 ? <Notice>{t('Há menos de dois caminhos distintos vinculados neste cofre. Os projetos que já usam a mesma chave contam uma única vez.')}</Notice>
        : count > 60 ? <Notice kind="warning">{t('Há {count} caminhos vinculados. A comparação aceita até 60 por cofre.', {count})}</Notice>
        : groups === undefined ? <small>{t('{count} caminhos distintos para comparar', {count})}</small>
        : groups.length === 0 ? <Notice kind="success">{t('Nenhum valor repetido entre os caminhos vinculados.')}</Notice> :
          <>
            {groups.map((group,index) => <div key={index} className="stack inset">
              <strong>{t('Mesmo valor · grupo {index}', {index:index+1})}</strong>
              {group.map(path => <div key={path}><code>{path}</code>
                <div className="small">{projects.filter(p => Object.values(p.bindings).includes(path)).map(p => projectTitle(p,ws.demo) + ' (' + p.env + ')').join(', ')}</div></div>)}
            </div>)}
            <p>{t('Se os projetos puderem compartilhar a chave, use “Editar” em cada projeto e escolha o mesmo caminho. As chaves antigas serão preservadas.')}</p>
          </>}
      {error && <Notice kind="error">{error}</Notice>}
      {!ws.demo && !groups && count >= 2 && count <= 60 && <PasswordField busy={busy}/>}
      <div className="actions"><button type="button" onClick={close} disabled={busy}>{t('Fechar')}</button>
        {!groups && count >= 2 && count <= 60 && <button className="primary" type="submit" disabled={busy}>{busy ? <Loader>{t('Comparando')}</Loader> : ws.demo ? t('Simular comparação') : t('Comparar agora')}</button>}
      </div>
    </form>
  </Modal>
}

export function Projects({ scope, focus, openKey }: {scope: Scope; focus: string; openKey: (path: string) => void}) {
  const { projects, ws, keys, refresh, loaded } = scope
  const [selected, setSelected] = useState(focus)
  const [modal, setModal] = useState<'new'|'edit'|'approve'|'import'|'compare'|'export'>()
  const [check, setCheck] = useState<{ok:boolean;missing:string[];outdated:string[]}>()
  const { busy, error, run, setError } = useTask()
  const p = projects.find(x => projectId(x) === selected) || projects[0]
  const key = { workspace:ws.workspace, project:p?.project, env:p?.env, revision:p?.revision }
  const [now,setNow] = useState(() => Date.now())
  useEffect(() => {
    if (!p || ws.demo) return
    const next = Math.min(...p.grantExpiries.map(expiry => expiry * 1000).filter(t => t > now))
    if (!Number.isFinite(next)) return
    const timer = window.setTimeout(() => setNow(Date.now()), Math.max(0,next - Date.now() + 10))
    return () => clearTimeout(timer)
  }, [p, now, ws.demo])
  function close() { setModal(undefined); setCheck(undefined) }
  function doctor() {
    void run(async () => {
      setCheck(undefined)
      setCheck(await rpc('doctor', key))
    })
  }
  function act(action: 'revoke'|'run', command: string[]) {
    void run(async () => {
      const { code } = await rpc<{code?:number}>(action, {...key,command,quiet:true})
      setCheck(undefined)
      await refresh(action === 'revoke' ? t('Autorização revogada.') : code === 0 ? t('Execução concluída.') : t('O processo terminou com código {code}.', {code:code ?? '—'}))
      if (action === 'run' && code !== 0) setError(t('O comando terminou com código {code}. Confira o programa localmente.', {code:code ?? '—'}))
    })
  }
  return <>
    <div className="heading between">
      <div><h1>{t('Projetos')}</h1><small>{t('Vínculos por projeto e ambiente')}</small></div>
      <div className="row wrap">
        <button disabled={busy || !loaded} onClick={() => setModal('compare')}><GitCompareArrows size={16}/> {t('Comparar chaves')}</button>
        <button className="primary" disabled={busy || !loaded} onClick={() => setModal('new')}><Plus size={16}/> {t('Novo projeto')}</button>
      </div>
    </div>
    {error && <Notice kind="error">{error}</Notice>}
    {!loaded ? <Loader>{t('Consultando projetos…')}</Loader> : !p ? <Empty icon={Folder} title={t('Vincule seu primeiro projeto')}>{t('Crie um projeto para escolher as chaves que cada ambiente vai receber.')}</Empty> :
      <div className="split">
        <section className="inventory">
          <div className="inventory-list">
            {projects.map(x => <button disabled={busy} key={projectId(x)} aria-pressed={p === x} onClick={() => {setSelected(projectId(x));setError('');setCheck(undefined)}}>
              <Folder size={16}/><span className="grow"><strong>{projectTitle(x, ws.demo)}</strong><small>{x.env}</small></span>
            </button>)}
          </div>
        </section>
        <section className="detail project">
          <div className="between">
            <div className="grow"><h2>{projectTitle(p,ws.demo)} <span className="version">{p.env}</span></h2><code>{p.dir}</code></div>
            <button className="mini" disabled={busy} onClick={() => setModal('edit')}><Pencil size={14}/> {t('Editar')}</button>
          </div>
          <div className="row wrap">
            <button className="mini" disabled={busy} onClick={doctor}><ClipboardCheck size={15}/> {t('Verificar')}</button>
            {!ws.demo && <>
              <button className="mini" disabled={busy} onClick={() => setModal('import')}><FileInput size={15}/> {t('Importar .env')}</button>
              <button className="mini" disabled={busy || !Object.keys(p.bindings).length} onClick={() => setModal('export')}><Download size={15}/> {t('Exportar .env')}</button>
            </>}
          </div>
          {busy && <Loader>{t('Operação em andamento…')}</Loader>}
          {check && <Notice kind={check.ok && !check.outdated.length ? 'success' : 'warning'}>
            {!check.missing.length && !check.outdated.length ? t('Vínculos conferidos.') : <>
              {!!check.missing.length && <div>{t('Ausentes: {names}', {names:check.missing.join(', ')})}</div>}
              {!!check.outdated.length && <div>{t('Versão anterior: {names}', {names:check.outdated.join(', ')})}</div>}
            </>}
          </Notice>}
          <section><h3>{t('Variáveis')}</h3>
            {!Object.keys(p.bindings).length && <p className="small">{t('Edite os vínculos para adicionar variáveis.')}</p>}
            {Object.entries(p.bindings).map(([name, path]) => {
              const item = keys.find(k => k.path === path)
              return <button className="project-binding" key={name} disabled={!item} onClick={() => openKey(path)}>
                <Link2 size={15}/><span className="grow"><strong>{name}</strong><code>{path}</code></span>
                {item ? <span className="version">v{item.version}</span> : <span className="stale">{t('Ausente')}</span>}
              </button>
            })}
          </section>
          <section>
            <div className="between"><h3>{t('Comandos autorizados')}</h3>{!ws.demo && <button className="link" disabled={busy} onClick={() => setModal('approve')}><ShieldCheck size={15}/> {t('Autorizar')}</button>}</div>
            {!p.commands.length && <p className="small">{t('Nenhum comando autorizado para este ambiente.')}</p>}
            {p.commands.map((c,i) => <div className="command row" key={JSON.stringify(c)}>
              <Terminal size={15}/><div className="grow">
                <code>{c.map(s => /\s/.test(s) ? JSON.stringify(s) : s).join(' ')}</code>
                {!ws.demo && <small>{p.grantExpiries[i] * 1000 > now ? t('Até {date}', {date:readableDate(p.grantExpiries[i],true)}) : t('Autorização expirada')}</small>}
              </div>
              <button className="mini" disabled={busy || (!ws.demo && !(p.grantExpiries[i] * 1000 > now))} onClick={() => act('run',c)}><Play size={13}/>{ws.demo ? t('Simular') : t('Executar')}</button>
              {!ws.demo && <button className="icon-button danger" title={t('Revogar autorização')} aria-label={t('Revogar autorização')} disabled={busy} onClick={() => act('revoke',c)}><ShieldOff size={15}/></button>}
            </div>)}
            {!ws.demo && <p className="small">{t('Use o desktop para tarefas curtas e sem saída de terminal. Execute servidores e tarefas interativas pela CLI.')}</p>}
          </section>
        </section>
      </div>}
    {modal === 'new' && <ProjectForm scope={scope} close={close}/>}
    {modal === 'compare' && <Compare scope={scope} close={close}/>}
    {p && modal === 'edit' && <ProjectForm scope={scope} close={close} project={p}/>}
    {p && modal === 'approve' && <CommandForm key={p.revision} scope={scope} close={close} project={p}/>}
    {p && modal === 'export' && <ExportForm key={p.revision} scope={scope} close={close} project={p}/>}
    {p && modal === 'import' && <ImportForm scope={scope} close={close} project={p}/>}
  </>
}
