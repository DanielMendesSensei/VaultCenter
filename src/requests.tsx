import { t } from './i18n'
import { useCallback, useEffect, useRef, useState, type FormEvent } from 'react'
import { Clock3, FileInput, Inbox, KeyRound, Layers3, Link2, LockKeyhole, ShieldCheck } from 'lucide-react'
import { BatchReview, batchItems } from './batch'
import { destination, rpc, useTask, type EnvItem, type Scope, type Workspace } from './api'
import { Actions, Empty, Field, Loader, Modal, Notice, readableDate, takePassword } from './ui'

const kinds = () => ({
  generate: { title:t('Gerar chave'), icon:KeyRound },
  save: { title:t('Salvar chave'), icon:LockKeyhole },
  bind: { title:t('Vincular chave'), icon:Link2 },
  import: { title:t('Importar .env'), icon:FileInput },
})
export type Pending = {
  id:string; workspace:string; project:string; env:string; dir:string; revision:string
  created:number; expires:number; kind:keyof ReturnType<typeof kinds>; newProject?:boolean; name?:string; reference?:string; defaultPath?:string
}
type Preview = EnvItem & { defaultPath:string; matchPath:string | null; comparisonLimited?:boolean }

// This read must not count as activity. The vault remounts on lock and workspace
// changes, and a late poll must never restore a resolved request or its badge.
export function useRequestInbox(ws: Workspace, refreshId: number) {
  const [items, setItems] = useState<Pending[]>()
  const [checkedAt, setCheckedAt] = useState(0)
  const [error, setError] = useState('')
  const seq = useRef(0)
  const live = useRef(false)
  const reload = useCallback(async () => {
    if (ws.demo || !live.current) return
    const turn = ++seq.current
    const started = Date.now()
    try {
      const result = await rpc<Pending[]>('pendingRequests', {workspace:ws.workspace})
      if (turn !== seq.current) return
      setItems(result.filter(item => item.workspace === ws.workspace && item.expires * 1000 > Date.now()))
      setCheckedAt(started)
      setError('')
    } catch (err) {
      if (turn === seq.current) setError(err instanceof Error ? err.message : t('Não foi possível consultar os pedidos.'))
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
  return { items, error, reload, resolve, checkedAt }
}

export type RequestProps = {scope:Scope; inbox:ReturnType<typeof useRequestInbox>}
type Props = RequestProps & {focusId?:string; clearFocus?:()=>void}

export function Requests({scope, inbox, focusId, clearFocus}: Props) {
  const [review, setReview] = useState<{item:Pending; reject:boolean}>()
  const [batch, setBatch] = useState<{requests:Pending[]; target?:string}>()
  const { items, error, reload } = inbox
  const batchable = scope.ws.local && !scope.ws.demo ? batchItems(items ?? [], focusId) : []
  useEffect(() => {
    if (!focusId || !items) return
    const item = items.find(entry => entry.id === focusId && entry.expires * 1000 > Date.now())
    if (item && !review && !batch && !error && scope.loaded && !document.querySelector('dialog[open]')) {
      if (batchable.some(p => p.id === focusId)) setBatch({requests:batchable,target:focusId})
      else setReview({item,reject:false})
    }
    clearFocus?.()
  }, [focusId,items])
  return <>
    <div className="heading"><div className="between wrap"><h1>{t('Pedidos da IA')}</h1>
      {!!batchable.length && <button className="primary" disabled={!!error || !scope.loaded}
        onClick={() => setBatch({requests:batchable})}><Layers3 size={16}/>{t('Revisar lote')} ({batchable.length})</button>}</div>
      <small>{t('Revise cada pedido deste cofre. A IA só recebe os nomes e caminhos que você aprovar.')}</small>
    </div>
    {error && <div className="between"><Notice kind="error">{error}</Notice><button onClick={reload}>{t('Atualizar pedidos')}</button></div>}
    {!items && !error && <Loader>{t('Consultando pedidos…')}</Loader>}
    {items && !items.length && !error && <Empty title={t('Nenhum pedido pendente')} icon={Inbox}>
      {t('Quando a IA solicitar uma chave pelo MCP, o pedido aparecerá aqui para sua aprovação.')}
    </Empty>}
    {!!items?.length && <section className="panel request-list" aria-label={t('Pedidos pendentes')}>
      {items.map(item => {
        const { title, icon:Icon } = kinds()[item.kind]
        return <article key={item.id} className="row">
          <span className="symbol"><Icon size={19}/></span>
          <div className="grow">
            <h3>{title} {item.name && <code>{item.name}</code>}</h3>
            <div className="row compact wrap small">
              <strong>{item.project}</strong><span className="version">{item.env}</span>
              <span className="row compact"><Clock3 size={13}/> {t('Expira em {date}', {date:readableDate(item.expires, true)})}</span>
            </div>
          </div>
          <button className="ghost danger" disabled={!!error} onClick={() => setReview({item,reject:true})}>{t('Recusar')}</button>
          <button disabled={!!error || !scope.loaded} onClick={() => setReview({item,reject:false})}>{t('Revisar')}</button>
        </article>
      })}
    </section>}
    {review && <Review {...review} scope={scope} inbox={inbox} close={() => setReview(undefined)}/>}
    {batch && <BatchReview {...batch} scope={scope} inbox={inbox} close={() => setBatch(undefined)}/>}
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
        scope.notify(t('Pedido recusado. Nenhuma chave foi alterada.'))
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
      await scope.refresh(t('Pedido aprovado. Vínculos atualizados em {project} · {env}.', {project:item.project, env:item.env}))
    })
  }

  return <Modal title={reject ? t('Recusar pedido') : kinds()[kind].title} close={close} busy={busy} wide={!reject}>
    <form ref={formRef} className="stack request-form" onSubmit={submit} autoComplete="off">
      <div className="grant-scope inset">
        <div className="between wrap"><strong>{item.project} <span className="version">{item.env}</span></strong>
          <small>{destination(scope.ws)}</small></div>
        <code>{item.dir}</code>
        <small>{t('Pedido {id} · Expira em {date}', {id:id.slice(0,8), date:readableDate(item.expires,true)})}</small>
      </div>
      {!active && !busy ? <Notice kind="warning">{t('Este pedido expirou, mudou ou já foi atendido. Confira a lista atual.')}</Notice> :
      reject ? <p>{t('Recusar o pedido de {operation} para este ambiente? A IA receberá a recusa.', {operation:[kinds()[kind].title, name].filter(Boolean).join(' ')})}</p> :
      <>
        {item.newProject && <Notice>{t('Ao aprovar, você cadastrará este novo projeto no cofre local com a pasta e o ambiente mostrados acima.')}</Notice>}
        {kind === 'generate' && <p>{t('O VaultCenter vai gerar 32 bytes aleatórios e salvar a chave em formato hexadecimal.')}</p>}
        {kind === 'save' && <p>{t('Cole a credencial diretamente aqui. O valor fica fora da conversa com a IA.')}</p>}
        {kind === 'bind' && !reference && <Field label={t('Chave existente')}>
          <select className="mono" required disabled={busy} value={choice} onChange={e => {setChoice(e.target.value);setReviewed(false)}}>
            <option value="">{scope.keys.length ? t('Escolha a chave a vincular') : t('Nenhuma chave disponível')}</option>
            {scope.keys.map(k => <option key={k.path} value={k.path}>{k.path}</option>)}
          </select>
        </Field>}
        {!importing && <div className="request-link"><code>{name}</code><span>→</span><code>{path || t('Selecione uma chave')}</code></div>}
        {path && !available && <Notice kind="warning">{kind === 'bind'
          ? t('A chave solicitada não está disponível neste cofre. Atualize a lista antes de revisar.')
          : t('Esse caminho já contém uma chave. Para reutilizá-la, recuse este pedido e peça um vínculo à IA.')}</Notice>}
        {kind === 'save' && available && <Field label={t('Valor da chave')}>
          <input type="password" required autoComplete="off" spellCheck={false} name="secret" disabled={busy}
            onChange={() => setReviewed(false)}/>
        </Field>}
        {importing && <>
          {previewing && <p>{t('Escolha um .env na pasta do projeto.')} {scope.ws.local
            ? t('A prévia compara os valores com os do cofre local sem exibi-los.')
            : t('A prévia identifica valores repetidos no arquivo sem consultar os valores na AWS.')}</p>}
          {!file && navigator.platform.startsWith('Linux') &&
            <small>{t('Se o arquivo estiver oculto, pressione Ctrl + H na janela de seleção.')}</small>}
          <div className="between"><code>{file || t('Nenhum arquivo selecionado')}</code>
            <button type="button" disabled={busy} onClick={choose}><FileInput size={15}/>{file ? t('Trocar arquivo') : t('Escolher .env')}</button>
          </div>
          {preview && <>
            {preview.some(row => row.comparisonLimited) &&
              <Notice kind="warning">{t('A comparação de valores incluiu apenas as primeiras 60 chaves do cofre local.')}</Notice>}
            <div className="between"><strong>{t('Selecionadas ({count})', {count:selected.size})}</strong>
              <button type="button" className="link" disabled={busy} onClick={resetPreview}>{t('Refazer prévia')}</button></div>
            {!preview.length && <p>{t('Nenhuma variável reconhecida. Escolha outro arquivo.')}</p>}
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
                    <span><code>{row.name}</code>{row.sensitive && <small> {t('· sensível')}</small>}
                      {row.duplicateOf && <small> {t('· mesmo valor de {name}', {name:row.duplicateOf})}</small>}
                      {bound ? <small> {t('· mantém o vínculo atual')}</small> : row.matchPath && <small> {t('· já existe no cofre')}</small>}</span>
                  </label>
                  {target && !bound && (canReuse || canShare) && <select aria-label={t('Destino de {name}', {name:row.name})} className="mono" disabled={busy}
                    value={target} onChange={e => select(row.name,e.target.value)}>
                    <option value={row.defaultPath}>{row.defaultPath}</option>
                    {canReuse && <option value={row.matchPath!}>{t('Reutilizar {path}', {path:row.matchPath!})}</option>}
                    {canShare &&
                      <option value={source}>{t('Compartilhar com {name} · {path}', {name:row.duplicateOf!, path:source!})}</option>}
                  </select>}
                  {target && (bound || (!canReuse && !canShare) || target.length > 42) && <code>{target}</code>}
                </div>
              })}
            </div>
          </>}
        </>}
        {!previewing && <>
          <Notice>{t('A IA receberá apenas os nomes e caminhos aprovados. A alteração dos vínculos revoga as autorizações de comandos deste ambiente.')}</Notice>
          <label className="check"><input type="checkbox" checked={reviewed} disabled={!valid || busy}
            onChange={e => setReviewed(e.target.checked)}/>{t('Conferi o projeto, o ambiente e os vínculos.')}</label>
        </>}
        {(!previewing || !!file) && <Field label={t('Senha local')}>
          <input key={file + String(previewing)} name="password" type="password" autoComplete="off" required disabled={busy}/>
        </Field>}
      </>}
      {(error || inbox.error) && <Notice kind="error">{error || inbox.error}</Notice>}
      {active || busy ? <Actions busy={busy} close={close}
        label={reject ? t('Recusar pedido') : previewing ? t('Ver prévia') : t('Aprovar pedido')}
        disabled={reject ? !!inbox.error : blocked || !valid || (!previewing && !reviewed)}/> :
        <div className="actions"><button type="button" onClick={close}>{t('Voltar aos pedidos')}</button></div>}
    </form>
  </Modal>
}
