import { useCallback, useEffect, useRef, useState, type FormEvent } from 'react'
import { Clock3, FileInput, Inbox, KeyRound, Link2, LockKeyhole, ShieldCheck } from 'lucide-react'
import { destination, rpc, useTask, type EnvItem, type Scope, type Workspace } from './api'
import { Actions, Empty, Field, Loader, Modal, Notice, readableDate, takePassword } from './ui'

const kinds = {
  generate: { title:'Gerar chave', icon:KeyRound },
  save: { title:'Salvar chave', icon:LockKeyhole },
  bind: { title:'Vincular chave', icon:Link2 },
  import: { title:'Importar .env', icon:FileInput },
}
type Pending = {
  id:string; workspace:string; project:string; env:string; dir:string; revision:string
  created:number; expires:number; kind:keyof typeof kinds; name?:string; reference?:string; defaultPath?:string
}
type Preview = EnvItem & { defaultPath:string; matchPath:string | null; comparisonLimited?:boolean }

// This read must not count as activity. The vault remounts on lock and workspace
// changes, and a late poll must never restore a resolved request or its badge.
export function useRequestInbox(ws: Workspace, refreshId: number) {
  const [items, setItems] = useState<Pending[]>()
  const [error, setError] = useState('')
  const seq = useRef(0)
  const live = useRef(false)
  const reload = useCallback(async () => {
    if (ws.demo || !live.current) return
    const turn = ++seq.current
    try {
      const result = await rpc<Pending[]>('pendingRequests', {workspace:ws.workspace})
      if (turn !== seq.current) return
      setItems(result.filter(item => item.workspace === ws.workspace && item.expires * 1000 > Date.now()))
      setError('')
    } catch (err) {
      if (turn === seq.current) setError(err instanceof Error ? err.message : 'Não foi possível consultar os pedidos.')
    }
  }, [ws.workspace, ws.demo])
  useEffect(() => {
    if (ws.demo) return
    live.current = true
    const timer = window.setInterval(reload, 5000)
    window.addEventListener('focus', reload)
    return () => {
      live.current = false
      seq.current++
      window.clearInterval(timer)
      window.removeEventListener('focus', reload)
    }
  }, [reload, ws.demo])
  useEffect(() => { if (refreshId) void reload() }, [reload, refreshId])
  function resolve(id: string) {
    if (!live.current) return false
    seq.current++
    setItems(prev => prev?.filter(item => item.id !== id))
    return true
  }
  return { items, error, reload, resolve }
}

type Props = {scope:Scope; inbox:ReturnType<typeof useRequestInbox>}

export function Requests({scope, inbox}: Props) {
  const [review, setReview] = useState<{item:Pending; reject:boolean}>()
  const { items, error, reload } = inbox
  return <>
    <div className="heading"><h1>Pedidos da IA</h1>
      <small>Revise cada pedido deste cofre. A IA só recebe os nomes e caminhos que você aprovar.</small>
    </div>
    {error && <div className="between"><Notice kind="error">{error}</Notice><button onClick={reload}>Atualizar pedidos</button></div>}
    {!items && !error && <Loader>Consultando pedidos…</Loader>}
    {items && !items.length && !error && <Empty title="Nenhum pedido pendente" icon={Inbox}>
      Quando a IA solicitar uma chave pelo MCP, o pedido aparecerá aqui para sua aprovação.
    </Empty>}
    {!!items?.length && <section className="panel request-list" aria-label="Pedidos pendentes">
      {items.map(item => {
        const { title, icon:Icon } = kinds[item.kind]
        return <article key={item.id} className="row">
          <span className="symbol"><Icon size={19}/></span>
          <div className="grow">
            <h3>{title} {item.name && <code>{item.name}</code>}</h3>
            <div className="row compact wrap small">
              <strong>{item.project}</strong><span className="version">{item.env}</span>
              <span className="row compact"><Clock3 size={13}/> Expira em {readableDate(item.expires, true)}</span>
            </div>
          </div>
          <button className="ghost danger" disabled={!!error} onClick={() => setReview({item,reject:true})}>Recusar</button>
          <button disabled={!!error || !scope.loaded} onClick={() => setReview({item,reject:false})}>Revisar</button>
        </article>
      })}
    </section>}
    {review && <Review {...review} scope={scope} inbox={inbox} close={() => setReview(undefined)}/>}
  </>
}

function Review({item, reject, scope, inbox, close}: Props & {item:Pending; reject:boolean; close:()=>void}) {
  const { id, workspace, kind, name, reference, defaultPath } = item
  const { busy, run, error, setError } = useTask()
  const [file, setFile] = useState('')
  const [preview, setPreview] = useState<Preview[]>()
  const [selected, setSelected] = useState(new Map<string,string>())
  const [choice, setChoice] = useState('')
  const [reviewed, setReviewed] = useState(false)
  const formRef = useRef<HTMLFormElement>(null)
  useEffect(() => {
    const form = formRef.current
    return () => form?.querySelectorAll<HTMLInputElement>('input[type=password]').forEach(input => { input.value = '' })
  }, [])
  const active = inbox.items?.some(p => p.id === id && p.revision === item.revision)
  const project = scope.projects.find(p => p.revision === item.revision)
  const importing = kind === 'import'
  const previewing = importing && !preview
  const path = kind === 'bind' ? reference || choice : defaultPath
  const exists = scope.keys.some(key => key.path === path)
  const available = kind === 'bind' ? exists : !exists
  const valid = importing ? !!file && (previewing || selected.size > 0) : !!name && !!path && available
  const blocked = !scope.loaded || !!inbox.error || !active || item.expires * 1000 <= Date.now()

  function choose() {
    void run(async () => {
      const picked = await rpc<string | null>('chooseFile',{dir:item.dir})
      if (!picked) return
      setFile(picked)
      resetPreview()
    })
  }
  function resetPreview() {
    setPreview(undefined)
    setSelected(new Map())
    setReviewed(false)
    setError('')
  }
  function select(name:string, path?:string) {
    const next = new Map(selected)
    if (path) next.set(name,path)
    else next.delete(name)
    // A duplicate can share only an explicitly selected variable. Changing
    // that source must not silently redirect a previously reviewed binding.
    for (const row of preview ?? []) {
      if (row.duplicateOf === name && next.get(row.name) === selected.get(name)) next.delete(row.name)
    }
    setSelected(next)
    setReviewed(false)
  }
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = event.currentTarget
    if (busy || !active || inbox.error || (!reject && (blocked || !valid || (!previewing && !reviewed)))) return
    void run(async () => {
      if (reject) {
        await rpc('rejectRequest', {workspace,id})
        if (!inbox.resolve(id)) return
        close()
        scope.notify('Pedido recusado. Nenhuma chave foi alterada.')
        void inbox.reload()
        return
      }
      const password = takePassword(form)
      if (previewing) {
        setPreview(await rpc<Preview[]>('previewRequest', {workspace,id,file,password}))
        return
      }
      const bindings = importing ? Object.fromEntries(selected) : {[name!]:path!}
      // Keep both inputs uncontrolled. Read them only at submit time and
      // clear the DOM before opening the native confirmation dialog.
      const secret = form.elements.namedItem('secret') as HTMLInputElement | null
      const value = secret?.value
      if (secret) secret.value = ''
      setReviewed(false)
      await rpc('approveRequest', {workspace,id,password,bindings,
        ...(importing ? {file} : {}), ...(kind === 'save' ? {value} : {})})
      if (!inbox.resolve(id)) return
      close()
      await scope.refresh('Pedido aprovado. Vínculos atualizados em ' + item.project + ' · ' + item.env + '.')
    })
  }

  return <Modal title={reject ? 'Recusar pedido' : kinds[kind].title} close={close} busy={busy} wide={!reject}>
    <form ref={formRef} className="stack request-form" onSubmit={submit} autoComplete="off">
      <div className="grant-scope inset">
        <div className="between wrap"><strong>{item.project} <span className="version">{item.env}</span></strong>
          <small>{destination(scope.ws)}</small></div>
        <code>{item.dir}</code>
        <small>Pedido {id.slice(0,8)} · Expira em {readableDate(item.expires,true)}</small>
      </div>
      {!active && !busy ? <Notice kind="warning">Este pedido expirou, mudou ou já foi atendido. Confira a lista atual.</Notice> :
      reject ? <p>Recusar o pedido de <strong>{kinds[kind].title.toLowerCase()}</strong> {name && <code>{name}</code>} para este ambiente? A IA receberá a recusa.</p> :
      <>
        {kind === 'generate' && <p>O VaultCenter vai gerar 32 bytes aleatórios e salvar a chave em formato hexadecimal.</p>}
        {kind === 'save' && <p>Cole a credencial diretamente aqui. O valor fica fora da conversa com a IA.</p>}
        {kind === 'bind' && !reference && <Field label="Chave existente">
          <select className="mono" required disabled={busy} value={choice} onChange={e => {setChoice(e.target.value);setReviewed(false)}}>
            <option value="">{scope.keys.length ? 'Escolha a chave a vincular' : 'Nenhuma chave disponível'}</option>
            {scope.keys.map(k => <option key={k.path} value={k.path}>{k.path}</option>)}
          </select>
        </Field>}
        {!importing && <div className="request-link"><code>{name}</code><span>→</span><code>{path || 'Selecione uma chave'}</code></div>}
        {path && !available && <Notice kind="warning">{kind === 'bind'
          ? 'A chave solicitada não está disponível neste cofre. Atualize a lista antes de revisar.'
          : 'Esse caminho já contém uma chave. Para reutilizá-la, recuse este pedido e peça um vínculo à IA.'}</Notice>}
        {kind === 'save' && available && <Field label="Valor da chave">
          <input type="password" required autoComplete="off" spellCheck={false} name="secret" disabled={busy}
            onChange={() => setReviewed(false)}/>
        </Field>}
        {importing && <>
          {previewing && <p>Escolha um .env na pasta do projeto. {scope.ws.local
            ? 'A prévia compara os valores com os do cofre local sem exibi-los.'
            : 'A prévia identifica valores repetidos no arquivo sem consultar os valores na AWS.'}</p>}
          {!file && navigator.platform.startsWith('Linux') &&
            <small>Se o arquivo estiver oculto, pressione Ctrl + H na janela de seleção.</small>}
          <div className="between"><code>{file || 'Nenhum arquivo selecionado'}</code>
            <button type="button" disabled={busy} onClick={choose}><FileInput size={15}/>{file ? 'Trocar arquivo' : 'Escolher .env'}</button>
          </div>
          {preview && <>
            {preview.some(row => row.comparisonLimited) &&
              <Notice kind="warning">A comparação de valores incluiu apenas as primeiras 60 chaves do cofre local.</Notice>}
            <div className="between"><strong>Selecionadas ({selected.size})</strong>
              <button type="button" className="link" disabled={busy} onClick={resetPreview}>Refazer prévia</button></div>
            {!preview.length && <p>Nenhuma variável reconhecida. Escolha outro arquivo.</p>}
            <div className="request-import">
              {preview.map(row => {
                const source = row.duplicateOf && selected.get(row.duplicateOf)
                const target = selected.get(row.name)
                const bound = project && Object.hasOwn(project.bindings, row.name)
                const canReuse = row.matchPath && row.matchPath !== row.defaultPath
                const canShare = source && source !== row.defaultPath && source !== row.matchPath
                return <div className="import-item" key={row.name}>
                  <label className="check">
                    <input type="checkbox" disabled={busy} checked={!!target} onChange={e => select(row.name, e.target.checked ? row.defaultPath : undefined)}/>
                    <span><code>{row.name}</code>{row.sensitive && <small> · sensível</small>}
                      {row.duplicateOf && <small> · mesmo valor de {row.duplicateOf}</small>}
                      {bound ? <small> · mantém o vínculo atual</small> : row.matchPath && <small> · já existe no cofre</small>}</span>
                  </label>
                  {target && !bound && (canReuse || canShare) && <select aria-label={'Destino de ' + row.name} className="mono" disabled={busy}
                    value={target} onChange={e => select(row.name,e.target.value)}>
                    <option value={row.defaultPath}>{row.defaultPath}</option>
                    {canReuse && <option value={row.matchPath!}>Reutilizar {row.matchPath}</option>}
                    {canShare &&
                      <option value={source}>Compartilhar com {row.duplicateOf} · {source}</option>}
                  </select>}
                  {target && (bound || (!canReuse && !canShare) || target.length > 42) && <code>{target}</code>}
                </div>
              })}
            </div>
          </>}
        </>}
        {!previewing && <>
          <Notice>A IA receberá apenas os nomes e caminhos aprovados. A alteração dos vínculos revoga as autorizações de comandos deste ambiente.</Notice>
          <label className="check"><input type="checkbox" checked={reviewed} disabled={!valid || busy}
            onChange={e => setReviewed(e.target.checked)}/>Conferi o projeto, o ambiente e os vínculos.</label>
        </>}
        {(!previewing || !!file) && <Field label="Senha local">
          <input key={file + String(previewing)} name="password" type="password" autoComplete="off" required disabled={busy}/>
        </Field>}
      </>}
      {(error || inbox.error) && <Notice kind="error">{error || inbox.error}</Notice>}
      {active || busy ? <Actions busy={busy} close={close}
        label={reject ? 'Recusar pedido' : previewing ? 'Ver prévia' : 'Aprovar pedido'}
        disabled={reject ? !!inbox.error : blocked || !valid || (!previewing && !reviewed)}/> :
        <div className="actions"><button type="button" onClick={close}>Voltar aos pedidos</button></div>}
    </form>
  </Modal>
}
