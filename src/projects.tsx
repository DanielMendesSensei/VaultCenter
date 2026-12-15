import { useEffect, useState, type FormEvent } from 'react'
import { ClipboardCheck, Download, FileInput, Folder, FolderOpen, GitCompareArrows, Link2, Minus, Pencil, Play, Plus, ShieldCheck, ShieldOff, Terminal, Trash2 } from 'lucide-react'
import { basePath, destination, envPattern, idPattern, projectId, projectTitle, rpc, type EnvItem, type Project, type Scope, useTask } from './api'
import { Actions, Empty, Field, Loader, Modal, Notice, PasswordField, readableDate, takePassword } from './ui'

type ProjectProps = { scope: Scope; close: () => void; project?: Project }
type Mapping = { name: string; path: string }
const mappings = (p?: Project) => Object.entries(p?.bindings ?? {}).map(([name, path]) => ({ name, path }))

function Directory({ value, setValue, disabled }: { value: string; setValue: (path: string) => void; disabled: boolean }) {
  const { run, busy, error } = useTask()
  return <Field label="Pasta do projeto">
    <div className="row">
      <input value={value} onChange={e => setValue(e.target.value)} className="mono" spellCheck={false} required disabled={disabled || busy}/>
      <button type="button" disabled={disabled || busy} onClick={() => run(async () => {
        const dir = await rpc<string | null>('chooseDir')
        if (dir) setValue(dir)
      })}><FolderOpen size={15}/> Escolher</button>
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
      <Field label="Projeto"><input data-focus value={project} onChange={e => setProject(e.target.value)} required pattern={idPattern} disabled={frozen} placeholder="meu-app"/></Field>
      <Field label="Ambiente"><input value={env} onChange={e => setEnv(e.target.value)} required pattern={idPattern} disabled={frozen} placeholder="dev"/></Field>
    </div>
    {demo ? <small>Pasta simulada <code>/demo/{project}</code></small> : <Directory value={dir} setValue={setDir} disabled={frozen}/>}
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
      if (!target && projects.some(p => p.project === project && p.env === env)) throw new Error('Esse projeto e ambiente já existem. Selecione o cadastro existente para editar os vínculos.')
      if (new Set(rows.map(row => row.name)).size !== rows.length) throw new Error('Cada variável deve aparecer apenas uma vez por ambiente.')
      const saved = await rpc<Project>('bind', { workspace:ws.workspace, project, env, dir:ws.demo ? '/demo/' + project : dir, bindings:Object.fromEntries(rows.map(r => [r.name, r.path])) })
      if (ws.demo) await rpc('approve', {workspace:'demo',project,env,command:['simular'],revision:saved.revision,dir:saved.dir,bindings:saved.bindings,ttlMinutes:60})
      close()
      await refresh('Vínculos de ' + project + ' salvos para ' + env + '.')
    })
  }
  return <Modal title={keyPath ? 'Vincular chave' : initial ? 'Editar vínculos' : 'Novo projeto'} wide close={close} busy={busy}>
    <form className="stack" onSubmit={submit}>
      {keyPath && <><code>{keyPath}</code><Field label="Destino"><select value={target ? projectId(target) : ''} onChange={e => changeTarget(e.target.value)}>
        <option value="">Novo projeto ou ambiente</option>
        {projects.map(p => <option key={projectId(p)} value={projectId(p)}>{projectTitle(p, ws.demo)} · {p.env}</option>)}
      </select></Field></>}
      <Identity {...{project, env, dir, setProject, setEnv, setDir, frozen:!!target, demo:ws.demo}}/>
      <div className="between"><h3>Variáveis de ambiente</h3>
        <button type="button" className="mini" disabled={!keys.length} onClick={() => setRows([...rows, { name: '', path: keyPath || '' }])}><Plus size={14}/> Adicionar variável</button>
      </div>
      {rows.map((r, index) => <div className="mapping" key={index}>
        <input className="mono" aria-label={'Variável ' + (index+1)} value={r.name} placeholder="API_KEY" required pattern={envPattern} spellCheck={false}
          onChange={e => update(index, {name:e.target.value})}/>
        <select className="mono" aria-label={'Chave ' + (index+1)} required value={r.path} onChange={e => update(index, {path:e.target.value})}>
          <option value="">Escolha uma chave</option>
          {r.path && !keys.some(k => k.path === r.path) && <option value={r.path}>{r.path} (indisponível)</option>}
          {keys.map(k => <option key={k.path}>{k.path}</option>)}
        </select>
        <button type="button" className="icon-button danger" onClick={() => setRows(rows.filter((_,i) => index !== i))} title="Remover vínculo" aria-label={'Remover vínculo ' + (index+1)}><Trash2 size={15}/></button>
      </div>)}
      {!rows.length && <p>Você pode salvar o projeto agora e vincular as chaves depois.</p>}
      {target && !ws.demo && <Notice>Ao alterar os vínculos, os comandos precisam de nova autorização. Remover um vínculo mantém a chave no cofre.</Notice>}
      {error && <Notice kind="error">{error}</Notice>}
      <Actions busy={busy} close={close} label={target ? 'Salvar vínculos' : 'Criar projeto'}/>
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
      if (!target && projects.some(x => projectId(x) === projectId({project,env}))) throw new Error('Selecione o projeto existente na lista para preservar os vínculos atuais.')
      if (!ready) {
        const result = await rpc<EnvItem[]>('preview', { workspace:ws.workspace, file })
        setBindings(new Map())
        setItems(result)
        setReady(true)
      } else {
        const result = await rpc<{imported:number}>('import', { workspace:ws.workspace, project, dir, env, file, bindings:Object.fromEntries(bindings) })
        close()
        await refresh(result.imported + ' variável(is) importada(s). O arquivo de origem foi preservado.')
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
  return <Modal title={ready ? 'Revisar importação' : 'Importar .env'} close={close} busy={busy} wide>
    <form className="stack" onSubmit={submit}>
      {!ready ? <>
        <p>Escolha um arquivo dentro da pasta do projeto. A prévia mostra os nomes das variáveis e aponta valores repetidos.</p>
        <Field label="Destino"><select value={target ? projectId(target) : ''} onChange={e => pickTarget(e.target.value)}>
          <option value="">Novo projeto ou ambiente</option>
          {projects.map(x => <option key={projectId(x)} value={projectId(x)}>{x.project} · {x.env}</option>)}
        </select></Field>
        <Identity {...{project, env, dir, setProject, setEnv, setDir, frozen:!!target, demo:false}}/>
        <div className="stack"><strong className="small">Arquivo de origem</strong>
          <div className="row"><input className="mono" aria-label="Arquivo .env" value={file} onChange={e => setFile(e.target.value)} required spellCheck={false}/>
            <button type="button" disabled={busy} onClick={chooseFile}><FileInput size={15}/> Escolher</button>
          </div>
        </div>
      </> : <>
        <div><strong>{project} · {env}</strong><p><code>{file}</code></p></div>
        <Notice>{destination(ws)}. Apenas as variáveis marcadas serão gravadas. Uma chave existente só será vinculada se o valor coincidir.</Notice>
        {!items.length && <p>Nenhuma variável reconhecida. Revise o arquivo e tente novamente.</p>}
        <datalist id="targets">{keys.map(k => <option key={k.path} value={k.path}/>)}</datalist>
        {items.map(item => {
          const duplicate = item.duplicateOf
          return <div className="import-item" key={item.name}>
            <label className="check">
              <input type="checkbox" checked={bindings.has(item.name)} onChange={e => update(item.name,e.target.checked ? pathFor(item.name) : undefined)}/>
              <span><code>{item.name}</code>{item.sensitive && <small> · sensível</small>}{duplicate && <small> · mesmo valor de {duplicate}</small>}</span>
            </label>
            {bindings.has(item.name) && <>
              <input aria-label={'Destino de ' + item.name} className="mono" list="targets" required value={bindings.get(item.name)}
                readOnly={target != null && Object.hasOwn(target.bindings, item.name)}
                onChange={e => update(item.name, e.target.value)} spellCheck={false}/>
              {duplicate && bindings.get(duplicate) && !target?.bindings[item.name] && <button type="button" className="link" onClick={() => update(item.name, bindings.get(duplicate))}>Usar o caminho de {duplicate}</button>}
            </>}
          </div>
        })}
      </>}
      {error && <Notice kind="error">{error}</Notice>}
      <Actions close={close} busy={busy} label={ready ? 'Importar seleção (' + bindings.size + ')' : 'Ver prévia'} disabled={ready && !bindings.size}>
        {ready && <button type="button" disabled={busy} onClick={() => { setReady(false); setError('') }}>Voltar</button>}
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
      await scope.refresh('Comando autorizado por ' + ttlMinutes + ' min.')
    })
  }
  return <Modal title="Autorizar comando" close={close} busy={busy} wide>
    <form className="stack grant-form" onSubmit={submit} autoComplete="off">
      <p><strong>{p.project} · {p.env}</strong> · {destination(scope.ws)}</p>
      <div className="pair">
        <Field label="Executável">
          <input data-focus className="mono" value={program} required placeholder="pnpm" onChange={e => { setProgram(e.target.value); setReviewed(false) }}/>
        </Field>
        <Field label="Validade em minutos (1 a 1.440)">
          <input type="number" min={1} max={1440} step={1} required value={ttlMinutes || ''} onChange={e => {setTtlMinutes(Number(e.target.value));setReviewed(false)}}/>
        </Field>
      </div>
      {args.map((arg,i) => <div className="row" key={i}>
        <input className="mono" aria-label={'Argumento ' + (i+1)} value={arg} required placeholder="dev" onChange={e => {
          setArgs(args.map((a,j) => j===i ? e.target.value : a))
          setReviewed(false)
        }}/>
        <button type="button" className="icon-button" aria-label="Remover argumento" onClick={() => { setArgs(args.filter((_,j) => j !== i)); setReviewed(false) }}><Minus size={16}/></button>
      </div>)}
      <div className="between wrap">
        <button type="button" className="mini" onClick={() => { setArgs([...args, '']); setReviewed(false) }}><Plus size={15}/> Adicionar argumento</button>
        <small>Nunca coloque segredos nos argumentos.</small>
      </div>
      <div className="inset grant-scope">
        <strong className="small">Variáveis autorizadas</strong>
        {Object.entries(p.bindings).map(([name,path]) => <code key={name}>{name} → {path}</code>)}
        {!Object.keys(p.bindings).length && <small>Nenhuma variável vinculada.</small>}
      </div>
      <Notice kind="warning">Mesmo com a janela bloqueada, o terminal e os agentes poderão executar este comando até a autorização expirar ou ser revogada. O programa e os processos filhos podem transmitir os valores.</Notice>
      <div className="pair grant-auth">
        <label className="check"><input type="checkbox" checked={reviewed} onChange={e => setReviewed(e.target.checked)}/>Confio neste programa e no código da pasta {p.dir}.</label>
        <PasswordField busy={busy}/>
      </div>
      {error && <Notice kind="error">{error}</Notice>}
      <Actions busy={busy} disabled={!program.trim() || !reviewed} label="Autorizar" close={close}/>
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
      scope.notify(count + ' variável(is) exportada(s) em texto simples. Mantenha o arquivo fora do Git.')
    })
  }
  return <Modal title="Exportar .env" close={close} busy={busy}>
    <form className="stack" autoComplete="off" onSubmit={submit}>
      <p><strong>{p.project} · {p.env}</strong> · {destination(scope.ws)}</p>
      <Notice kind="warning">O novo arquivo vai conter as chaves em texto simples. Qualquer programa com acesso ao arquivo poderá ler os valores. Mantenha-o fora do Git e de pastas sincronizadas.</Notice>
      <PasswordField busy={busy}/>
      {error && <Notice kind="error">{error}</Notice>}
      <Actions busy={busy} close={close} label="Escolher destino"/>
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
  return <Modal title="Comparar chaves" close={close} busy={busy}>
    <form className="stack" onSubmit={check} autoComplete="off">
      <p>{ws.demo ? 'Simulação com dados fictícios.' : destination(ws) + '.'} A comparação lê até 60 chaves vinculadas em memória e exibe apenas os caminhos com valores idênticos. Nenhuma chave será alterada.</p>
      {count < 2 ? <Notice>Há menos de dois caminhos distintos vinculados neste cofre. Os projetos que já usam a mesma chave contam uma única vez.</Notice>
        : count > 60 ? <Notice kind="warning">Há {count} caminhos vinculados. A comparação aceita até 60 por cofre.</Notice>
        : groups === undefined ? <small>{count} caminhos distintos para comparar</small>
        : groups.length === 0 ? <Notice kind="success">Nenhum valor repetido entre os caminhos vinculados.</Notice> :
          <>
            {groups.map((group,index) => <div key={index} className="stack inset">
              <strong>Mesmo valor · grupo {index + 1}</strong>
              {group.map(path => <div key={path}><code>{path}</code>
                <div className="small">{projects.filter(p => Object.values(p.bindings).includes(path)).map(p => projectTitle(p,ws.demo) + ' (' + p.env + ')').join(', ')}</div></div>)}
            </div>)}
            <p>Se os projetos puderem compartilhar a chave, use “Editar” em cada projeto e escolha o mesmo caminho. As chaves antigas serão preservadas.</p>
          </>}
      {error && <Notice kind="error">{error}</Notice>}
      {!ws.demo && !groups && count >= 2 && count <= 60 && <PasswordField busy={busy}/>}
      <div className="actions"><button type="button" onClick={close} disabled={busy}>Fechar</button>
        {!groups && count >= 2 && count <= 60 && <button className="primary" type="submit" disabled={busy}>{busy ? <Loader>Comparando</Loader> : ws.demo ? 'Simular comparação' : 'Comparar agora'}</button>}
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
      await refresh(action === 'revoke' ? 'Autorização revogada.' : code === 0 ? 'Execução concluída.' : 'O processo terminou com código ' + code + '.')
      if (action === 'run' && code !== 0) setError('O comando terminou com código ' + code + '. Confira o programa localmente.')
    })
  }
  return <>
    <div className="heading between">
      <div><h1>Projetos</h1><small>Vínculos por projeto e ambiente</small></div>
      <div className="row wrap">
        <button disabled={busy || !loaded} onClick={() => setModal('compare')}><GitCompareArrows size={16}/> Comparar chaves</button>
        <button className="primary" disabled={busy || !loaded} onClick={() => setModal('new')}><Plus size={16}/> Novo projeto</button>
      </div>
    </div>
    {error && <Notice kind="error">{error}</Notice>}
    {!loaded ? <Loader>Consultando projetos…</Loader> : !p ? <Empty icon={Folder} title="Vincule seu primeiro projeto">Crie um projeto para escolher as chaves que cada ambiente vai receber.</Empty> :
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
            <button className="mini" disabled={busy} onClick={() => setModal('edit')}><Pencil size={14}/> Editar</button>
          </div>
          <div className="row wrap">
            <button className="mini" disabled={busy} onClick={doctor}><ClipboardCheck size={15}/> Verificar</button>
            {!ws.demo && <>
              <button className="mini" disabled={busy} onClick={() => setModal('import')}><FileInput size={15}/> Importar .env</button>
              <button className="mini" disabled={busy || !Object.keys(p.bindings).length} onClick={() => setModal('export')}><Download size={15}/> Exportar .env</button>
            </>}
          </div>
          {busy && <Loader>Operação em andamento…</Loader>}
          {check && <Notice kind={check.ok && !check.outdated.length ? 'success' : 'warning'}>
            {!check.missing.length && !check.outdated.length ? 'Vínculos conferidos.' : <>
              {!!check.missing.length && <div>Ausentes: {check.missing.join(', ')}</div>}
              {!!check.outdated.length && <div>Versão anterior: {check.outdated.join(', ')}</div>}
            </>}
          </Notice>}
          <section><h3>Variáveis</h3>
            {!Object.keys(p.bindings).length && <p className="small">Edite os vínculos para adicionar variáveis.</p>}
            {Object.entries(p.bindings).map(([name, path]) => {
              const item = keys.find(k => k.path === path)
              return <button className="project-binding" key={name} disabled={!item} onClick={() => openKey(path)}>
                <Link2 size={15}/><span className="grow"><strong>{name}</strong><code>{path}</code></span>
                {item ? <span className="version">v{item.version}</span> : <span className="stale">Ausente</span>}
              </button>
            })}
          </section>
          <section>
            <div className="between"><h3>Comandos autorizados</h3>{!ws.demo && <button className="link" disabled={busy} onClick={() => setModal('approve')}><ShieldCheck size={15}/> Autorizar</button>}</div>
            {!p.commands.length && <p className="small">Nenhum comando autorizado para este ambiente.</p>}
            {p.commands.map((c,i) => <div className="command row" key={JSON.stringify(c)}>
              <Terminal size={15}/><div className="grow">
                <code>{c.map(s => /\s/.test(s) ? JSON.stringify(s) : s).join(' ')}</code>
                {!ws.demo && <small>{p.grantExpiries[i] * 1000 > now ? 'Até ' + readableDate(p.grantExpiries[i],true) : 'Autorização expirada'}</small>}
              </div>
              <button className="mini" disabled={busy || (!ws.demo && !(p.grantExpiries[i] * 1000 > now))} onClick={() => act('run',c)}><Play size={13}/>{ws.demo ? 'Simular' : 'Executar'}</button>
              {!ws.demo && <button className="icon-button danger" title="Revogar autorização" aria-label="Revogar autorização" disabled={busy} onClick={() => act('revoke',c)}><ShieldOff size={15}/></button>}
            </div>)}
            {!ws.demo && <p className="small">Use o desktop para tarefas curtas e sem saída de terminal. Execute servidores e tarefas interativas pela CLI.</p>}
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
