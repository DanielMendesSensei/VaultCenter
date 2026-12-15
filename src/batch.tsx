import { useEffect, useRef, useState, type FormEvent } from 'react'
import { Check, ChevronDown, FileInput, Link2, LockKeyhole, ShieldCheck } from 'lucide-react'
import { rpc, useTask } from './api'
import { t } from './i18n'
import type { Pending, RequestProps } from './requests'
import { Field, Loader, Modal, Notice, readableDate, takePassword } from './ui'
import './batch.css'

type Row = {
  name:string; defaultPath:string; suggested:boolean; blocked?:boolean; bound?:boolean
}
type Preview = {
  id:string; previewId?:string; rows:Row[]; file?:string; needsFile?:boolean; candidates?:string[]; error?:string
}
type Outcome = {id:string; status:'approved'|'failed'|'skipped'; count:number}
type Props = RequestProps & {requests:Pending[]; target?:string; close:()=>void}

// Always freeze the initial set. Polling may remove a request but must never
// add work to a review in progress. An explicit widget target wins a tie.
export function batchItems(items:Pending[], target?:string) {
  const seen = new Set<string>()
  const dirs = new Set<string>()
  const sorted = target ? [...items.filter(p => p.id === target),...items.filter(p => p.id !== target)] : items
  return sorted.filter(item => {
    if (item.env !== 'dev' || item.expires * 1000 <= Date.now() || seen.has(item.project) || dirs.has(item.dir)) return false
    if (item.kind !== 'import' && !(item.kind === 'bind' && item.reference)) return false
    seen.add(item.project)
    dirs.add(item.dir)
    return true
  }).slice(0,20)
}

const allowed = (row:Row) => !row.blocked && !row.bound
const suggested = (row:Row) => allowed(row) && row.suggested

function ProjectReview({item, preview, selected, change, choose, highlighted, expand, busy}: {
  item:Pending; preview:Preview; selected:Set<string>; change:(next:Set<string>)=>void
  choose:(file?:string)=>void; highlighted:boolean; expand:boolean; busy:boolean
}) {
  const [open,setOpen] = useState(expand || !!preview.needsFile || !!preview.error)
  const [all,setAll] = useState(false)
  const rows = preview.rows ?? []
  const picks = rows.filter(suggested)
  const active = !!preview.previewId && !preview.needsFile && !preview.error
  const binding = item.kind === 'bind'
  const visible = all || !picks.length || binding ? rows : rows.filter(r => suggested(r) || selected.has(r.name))
  const group = binding ? rows.filter(allowed) : picks
  const some = selected.size > 0
  const checked = some && group.every(r => selected.has(r.name))
  return <section className={'batch-project' + (highlighted ? ' targeted' : '')}>
    <div className="batch-heading">
      <input type="checkbox" aria-label={item.project} disabled={busy || !active || (!group.length && !some)}
        checked={checked} ref={el => { if (el) el.indeterminate = some && !checked }}
        onChange={() => change(checked ? new Set() : new Set([...selected,...group.map(r => r.name)]))}/>
      <button type="button" className="ghost batch-toggle" aria-expanded={open} onClick={() => setOpen(!open)}>
        <span className="grow">
          <span className="row compact wrap"><strong><bdi>{item.project}</bdi></strong><span className="version">{item.env}</span>
            {item.newProject && <small>{t('Novo projeto')}</small>}</span>
          <span className="row compact small">{binding ? <Link2 size={13}/> : <FileInput size={13}/>}
            {binding ? t('Vincular chave') : <code>{preview.file || item.dir}</code>}</span>
        </span>
        <b className="batch-count" dir="ltr">{selected.size} / {rows.length}</b>
        <ChevronDown size={16}/>
      </button>
    </div>
    {open && <div className="batch-detail">
      <div className="between wrap">
        <small>{t('Pedido {id} · Expira em {date}',{id:item.id.slice(0,8),date:readableDate(item.expires,true)})}</small>
        {!binding && <button type="button" className="link" onClick={() => choose()} disabled={busy}>
          {preview.file ? t('Trocar arquivo') : t('Escolher .env')}</button>}
      </div>
      {preview.error ? <Notice kind="warning">{binding ? t('A chave solicitada não está disponível neste cofre. Atualize a lista antes de revisar.') : t('Nenhuma variável reconhecida. Revise o arquivo e tente novamente.')}</Notice> :
        preview.needsFile ? <div className="batch-candidates"><p>{t('Escolha um .env na pasta do projeto.')}</p>
          {preview.candidates?.map(path => <button type="button" key={path} className="mini" disabled={busy}
            onClick={() => choose(path)}><FileInput size={14}/><code>{path}</code></button>)}</div> :
        !rows.length ? <Notice>{t('Nenhuma variável reconhecida. Escolha outro arquivo.')}</Notice> : <>
          {visible.map(row => <label className="batch-variable" key={row.name}>
            <input type="checkbox" checked={selected.has(row.name)} disabled={busy || !active || !allowed(row)}
              onChange={e => {
                const next = new Set(selected)
                if (e.target.checked) next.add(row.name)
                else next.delete(row.name)
                change(next)
              }}/>
            <code>{row.name}</code>
            {row.bound ? <small>{t('· mantém o vínculo atual')}</small> :
              row.blocked ? <small className="row compact"><LockKeyhole size={12}/>{t('Não processado')}</small> :
              <code>{row.defaultPath}</code>}
          </label>)}
          {!binding && !!picks.length && picks.length < rows.length &&
            <button type="button" className="link" onClick={() => setAll(!all)}>
              {all ? t('Somente sugestões') : t('Mostrar todas ({count})',{count:rows.length})}</button>}
        </>}
    </div>}
  </section>
}

export function BatchReview({requests, target, inbox, scope, close}:Props) {
  const workspace = scope.ws.workspace
  const {busy,run,error,setError} = useTask()
  const [previews,setPreviews] = useState<Preview[]>()
  const [selection,setSelection] = useState(new Map<string,Set<string>>())
  const [confirming,setConfirming] = useState(false)
  const [reviewed,setReviewed] = useState(false)
  const [results,setResults] = useState<Outcome[]>()
  const [now,setNow] = useState(Date.now)
  const formRef = useRef<HTMLFormElement>(null)
  const isLive = (item:Pending, at:number) => item.expires*1000 > at && inbox.items?.some(p =>
    p.id === item.id && p.revision === item.revision && p.workspace === workspace &&
    p.dir === item.dir && p.project === item.project && p.env === item.env)
  const live = requests.filter(p => isLive(p,now))
  const ready = live.flatMap(item => {
    const preview = previews?.find(p => p.id === item.id)
    return preview ? [{item,preview,selected:selection.get(item.id) ?? new Set<string>()}] : []
  })
  const picked = ready.filter(entry => entry.selected.size > 0)
  const total = picked.reduce((n,entry) => n + entry.selected.size,0)
  const count = ready.reduce((n,{item,preview}) => item.kind !== 'import' || !preview.previewId || preview.error || preview.needsFile
    ? n : n + preview.rows.filter(suggested).length, 0)
  const invalid = !!inbox.error || !scope.loaded || !scope.ws.local || scope.ws.demo
  const changed = [...selection].some(([id,rows]) => rows.size && !live.some(r => r.id === id))

  function resetConsent() {
    setReviewed(false)
    setConfirming(false)
    const field = formRef.current?.querySelector<HTMLInputElement>('input[type=password]')
    if (field) field.value = ''
  }
  function change(next:Map<string,Set<string>>) {
    resetConsent()
    setSelection(next)
    setError('')
  }
  function load() {
    change(new Map())
    setPreviews(undefined)
    void run(async () => {
      const items = live.map(({id}) => ({id}))
      if (!items.length || invalid) return
      const reply = await rpc<{items:Preview[]}>('previewBatch',{workspace,items})
      setPreviews(reply.items)
    })
  }
  useEffect(() => {
    load()
    const timer = window.setInterval(() => setNow(Date.now()),1000)
    return () => window.clearInterval(timer)
  }, [])
  useEffect(() => {
    const form = formRef.current
    return () => {
      const input = form?.querySelector<HTMLInputElement>('input[type=password]')
      if (input) input.value = ''
    }
  }, [confirming])
  useEffect(() => {
    if (!busy && !results && (changed || invalid)) {
      resetConsent()
      if (changed) setSelection(prev => new Map([...prev].filter(([id]) => live.some(r => r.id === id))))
    }
  }, [changed,invalid,busy,results])

  function choose(item:Pending, candidate?:string) {
    void run(async () => {
      const file = candidate ?? await rpc<string|null>('chooseFile',{dir:item.dir})
      if (!file) return
      const next = new Map(selection)
      next.delete(item.id)
      change(next)
      // The old token is invalid after refreshing even one file.
      setPreviews(prev => prev?.map(p => p.id === item.id ? {id:item.id,rows:[],needsFile:true} : p))
      const reply = await rpc<{items:Preview[]}>('previewBatch',{workspace,items:[{id:item.id,file}]})
      const preview = reply.items.find(p => p.id === item.id)
      if (preview) setPreviews(prev => prev?.map(p => p.id === item.id ? preview : p))
    })
  }
  function selectSuggested() {
    const next = new Map(selection)
    for (const {item,preview,selected} of ready) {
      if (item.kind !== 'import' || !preview.previewId || preview.error || preview.needsFile) continue
      next.set(item.id,new Set([...selected,...preview.rows.filter(suggested).map(r => r.name)]))
    }
    change(next)
  }
  function submit(event:FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = event.currentTarget
    if (busy || invalid || changed || !confirming || !reviewed || !total || results) return
    if (picked.some(({item,preview}) => !isLive(item,Date.now()) || !preview.previewId || preview.needsFile || preview.error)) {
      resetConsent()
      setNow(Date.now())
      return
    }
    const items = picked.map(({item,preview,selected}) => ({
      id:item.id, previewId:preview.previewId,
      ...(item.kind === 'import' ? {file:preview.file} : {}),
      bindings:Object.fromEntries(preview.rows.filter(r => allowed(r) && selected.has(r.name)).map(row => [row.name,row.defaultPath]))
    }))
    const password = takePassword(form)
    setReviewed(false)
    void run(async () => {
      try {
        const reply = await rpc<{results:Outcome[]}>('approveBatch',{workspace,items,password})
        setResults(reply.results)
        for (const outcome of reply.results) {
          if (outcome.status === 'approved') inbox.resolve(outcome.id)
        }
      } catch (e) {
        // Never replay a potentially consumed review, even after cancellation.
        setPreviews(undefined)
        setSelection(new Map())
        resetConsent()
        throw e
      } finally {
        void inbox.reload()
        await scope.refresh()
      }
    })
  }
  if (results) {
    const saved = results.reduce((n,item) => item.status === 'approved' ? n+item.count : n,0)
    const approved = results.filter(r => r.status === 'approved').length
    return <Modal title={t('Resultado')} busy={busy} close={close} wide>
      <div className="batch-stack">
        <Notice kind={approved === requests.length ? 'success' : 'warning'}>
          {t('Projetos')} · {approved}/{requests.length}{'　'}
          {t('Variáveis')} · {saved} / {results.length ? [...selection.values()].reduce((n,s) => n+s.size,0) : 0}
        </Notice>
        <div className="batch-list">
          {requests.map(item => {
            const r = results.find(row => row.id === item.id)
            return <div className="between wrap" key={item.id}>
              <strong><bdi>{item.project}</bdi></strong>
              {r?.status === 'approved' ? <span className="current"><Check size={15}/>{t('Concluído')} · {r.count}</span> :
                <span className="stale">{r?.status === 'failed' ? t('Falhou') : t('Não processado')}</span>}
            </div>
          })}
        </div>
        <div className="actions"><button className="primary" disabled={busy} onClick={close}>{t('Voltar aos pedidos')}</button></div>
      </div>
    </Modal>
  }
  return <Modal title={t('Revisar lote')} close={close} busy={busy} wide>
    <form className="batch-stack" ref={formRef} autoComplete="off" onSubmit={submit}>
      <div className="between wrap batch-overview">
        <div className="row compact"><ShieldCheck size={17}/><strong>{t('Cofre local')}</strong><span className="version">dev</span></div>
        <span aria-live="polite">{t('Projetos')} · {picked.length}/{live.length}　{t('Selecionadas ({count})',{count:total})}</span>
      </div>
      {live.length !== requests.length && <Notice kind="warning">{t('Este pedido expirou, mudou ou já foi atendido. Confira a lista atual.')}</Notice>}
      {(error || inbox.error) && <Notice kind="error">{error || inbox.error}</Notice>}
      {!previews ? busy ? <Loader>{t('Consultando pedidos…')}</Loader> :
        <div className="actions"><button type="button" onClick={close}>{t('Voltar aos pedidos')}</button>
          {!!live.length && <button type="button" className="primary" disabled={invalid} onClick={load}>{t('Refazer prévia')}</button>}</div> :
        confirming ? <>
          {picked.length < live.length && <Notice kind="warning">
            {t('Não processado')} · {live.filter(p => !selection.get(p.id)?.size).map(p => p.project).join(', ')}
          </Notice>}
          <div className="batch-list" key="confirm">
            {picked.map(({item,preview,selected}) => <section key={item.id} className="batch-confirm">
              <strong><bdi>{item.project}</bdi> <span className="version">{item.env}</span></strong>
              <code>{preview.file || item.dir}</code>
              {preview.rows.filter(r => selected.has(r.name)).map(row => <div key={row.name} className="batch-mapping">
                <code>{row.name}</code><code>{row.defaultPath}</code></div>)}
            </section>)}
          </div>
          <Notice>{t('A IA receberá apenas os nomes e caminhos aprovados. A alteração dos vínculos revoga as autorizações de comandos deste ambiente.')}</Notice>
          <label className="check"><input type="checkbox" disabled={busy || invalid || changed} checked={reviewed}
            onChange={e => setReviewed(e.target.checked)}/>{t('Conferi os projetos, os arquivos e os vínculos selecionados.')}</label>
          <Field label={t('Senha local')}><input type="password" name="password" autoComplete="off" required disabled={busy || invalid}/></Field>
          <div className="actions"><button type="button" disabled={busy} onClick={resetConsent}>{t('Voltar')}</button>
            <button type="submit" className="primary" disabled={busy || !total || !reviewed || changed || invalid}>
              {busy ? <Loader>{t('Aguarde')}</Loader> : t('Aprovar lote')}</button></div>
        </> : <>
          <div className="between wrap">
            <button className="mini" type="button" disabled={busy || invalid || !count} onClick={selectSuggested}>
              <Check size={14}/>{t('Selecionar sugestões')} ({count})</button>
            <button className="link" type="button" disabled={busy || !total} onClick={() => change(new Map())}>{t('Limpar seleção')}</button>
          </div>
          <div className="batch-list" key="pick">
            {ready.map(({item,preview,selected},index) => <ProjectReview key={item.id} item={item} preview={preview} selected={selected}
              highlighted={target === item.id} expand={index === 0} busy={busy || invalid}
              choose={path => choose(item,path)} change={next => change(new Map(selection).set(item.id,next))}/>)}
          </div>
          <div className="actions">
            <button type="button" disabled={busy} onClick={close}>{t('Cancelar')}</button>
            <button className="primary" type="button" disabled={busy || !total || invalid || changed}
              onClick={() => setConfirming(true)}>{t('Revisar')} ({total})</button>
          </div>
        </>}
    </form>
  </Modal>
}
