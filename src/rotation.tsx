import { useEffect, useRef, useState, type FormEvent } from 'react'
import { AlertCircle, Bell, CalendarClock, Check, History, RefreshCw } from 'lucide-react'
import { bindingsFor, projectTitle, rpc, useTask, type Key, type Project, type RotationRow, type Scope } from './api'
import { t } from './i18n'
import { Actions, Field, Loader, Modal, Notice, PasswordField, readableDate, takePassword } from './ui'
import './rotation.css'

export function useRotations({ ws, keys, loaded }: Scope) {
  const [rows, setRows] = useState<Map<string, RotationRow>>()
  const [failed, setFailed] = useState(false)
  useEffect(() => {
    if (!ws.local || ws.demo || !loaded || !keys.length) return
    let serial = 0
    async function poll() {
      const request = ++serial
      try {
        const result = await rpc<RotationRow[]>('rotationList', { workspace: ws.workspace })
        if (request !== serial) return
        setRows(new Map(result.map(row => [row.path, row])))
        setFailed(false)
      } catch {
        if (request !== serial) return
        setRows(undefined)
        setFailed(true)
      }
    }
    void poll()
    const timer = window.setInterval(poll, 60_000)
    window.addEventListener('focus', poll)
    return () => {
      serial++
      window.clearInterval(timer)
      window.removeEventListener('focus', poll)
    }
  }, [ws.workspace, ws.local, ws.demo, loaded, keys])
  return { rows, failed }
}

const statusText = (r: RotationRow) => ({
  expired: t('Chave vencida'),
  blocked: t('Rotação suspensa'),
  due: r.enabled ? t('Revisão pendente') : t('Chave antiga'),
  soon: t('Prazo próximo'),
  ok: !r.enabled ? t('Sem agendamento') : r.provider || r.mode === 'generate' ? t('Rotação automática') : t('Lembrete ativo'),
})[r.status]

export function RotationBadge({ row }: {row?: RotationRow}) {
  if (!row || row.status === 'ok' && !row.pendingRevocation) return null
  return <small className="rotation-badge" data-status={row.status}>
    <AlertCircle size={12}/>{row.pendingRevocation ? t('Revogação pendente') : statusText(row)}
  </small>
}

export function RotationStrip({ entry, row, failed, open, refresh }: {
  entry: Key; row?: RotationRow; failed: boolean; open: () => void; refresh: () => void
}) {
  if (!row || row.version !== entry.version) return <div className="rotation-strip between wrap">
    {failed || row ? <>
      <small>{t('Atualize os dados para consultar a rotação.')}</small>
      <button className="mini" onClick={refresh}><RefreshCw size={14}/>{t('Atualizar dados')}</button>
    </> : <Loader>{t('Consultando o cofre…')}</Loader>}
  </div>
  return <div className="rotation-strip between wrap" data-status={row.pendingRevocation ? 'due' : row.status}>
    <div className="row grow">
      <CalendarClock size={17}/>
      <div className="grow">
        <strong>{row.provider && 'OpenAI · '}{row.pendingRevocation ? t('Revogação pendente') : statusText(row)}</strong>
        <small>{row.status === 'blocked' ? t('Revise a política antes de continuar.') :
          row.enabled ? t('Próximo prazo em {date}', {date:readableDate(row.dueAt)}) :
          t('Última alteração em {date}', {date:readableDate(row.updated)})}</small>
      </div>
    </div>
    <button className="mini" onClick={open}><Bell size={14}/>{t('Rotação e alertas')}</button>
  </div>
}

function localDate(d: Date) {
  return [d.getFullYear(), String(d.getMonth()+1).padStart(2,'0'), String(d.getDate()).padStart(2,'0')].join('-')
}

function Timeline({ row }: {row: RotationRow}) {
  const labels = {
    enabled: t('Agendamento ativado'), disabled: t('Agendamento desativado'),
    rotated: t('Chave renovada'), updated: t('Política atualizada'),
    blocked: t('Rotação suspensa'), failed: t('Falhou'),
    verified: t('Nova credencial validada'), revoked: t('Chave anterior revogada'), pending: t('Aguardando os aplicativos'),
  }
  return <details className="rotation-history">
    <summary><History size={15}/>{t('Histórico de rotação')} ({row.events.length})</summary>
    {!row.events.length && <p>{t('Ainda não há eventos')}</p>}
    {[...row.events].sort((a,b) => b.time-a.time).map((event,i) =>
      <div key={i} className="between wrap">
        <span className="row compact">
          {event.ok ? <Check size={14} className="current"/> : <AlertCircle size={14} className="stale"/>}
          {labels[event.action] ?? t('Atividade')}
          {event.toVersion > 0 && <bdi className="version">
            {event.fromVersion > 0 && event.fromVersion !== event.toVersion && <>v{event.fromVersion} → </>}v{event.toVersion}
          </bdi>}
        </span>
        <small>{readableDate(event.time,true)}</small>
      </div>)}
  </details>
}

type Step = 'edit' | 'policy' | 'run'
type ReviewTarget = {row: RotationRow; links: ReturnType<typeof bindingsFor>}

function Impact({ links, row }: ReviewTarget) {
  if (!links.length) return null
  return <div className="rotation-links">
    <h3>{t('Aplicativos vinculados')}</h3>
    {links.map(({project,name,version})=><div className="between wrap" key={project.project+':'+project.env+':'+name}>
      <span>{projectTitle(project,false)} · {project.env} · <code>{name}</code></span>
      <small className={version && version!==row.version ? 'stale' : ''}>
        {!version ? t('Sem uso') : version === row.version ? t('v{version} · atual',{version}) : t('v{version} · anterior',{version})}
      </small>
    </div>)}
  </div>
}

function RotationForm({ row, links, busy, submit, error, close }: ReviewTarget & {
  busy: boolean; error: string; close: () => void
  submit: (action: 'rotationRun' | 'rotationPolicy', data: object) => void
}) {
  const [step, setStep] = useState<Step>('edit')
  const [enabled, setEnabled] = useState(row.enabled)
  const [mode, setMode] = useState(row.canGenerate ? row.mode : 'remind')
  const [days, setDays] = useState(String(row.intervalDays))
  const [warn, setWarn] = useState(String(row.warnDays))
  const [expires, setExpires] = useState(row.expiresAt ? localDate(new Date(row.expiresAt * 1000)) : '')
  const [checked, setChecked] = useState(false)
  const formRef = useRef<HTMLFormElement>(null)
  const reviewing = step !== 'edit'
  const runNow = step === 'run'
  const generating = runNow || enabled && mode === 'generate'
  const expiresAt = mode === 'remind' && expires ? Math.floor(new Date(expires+'T23:59:59').getTime() / 1000) : null
  const today = new Date()
  const lastDate = new Date(today)
  lastDate.setFullYear(today.getFullYear()+10)
  const canRun = row.canGenerate && row.enabled && row.mode === 'generate' && row.status !== 'blocked'
    && enabled && mode === row.mode && Number(days) === row.intervalDays && Number(warn) === row.warnDays
  const nextDue = Math.min(row.updated + Number(days) * 86400, expiresAt ?? Infinity)
  const payload = enabled ? { mode, intervalDays:Number(days), warnDays:Number(warn), expiresAt, enabled } :
    { mode:'remind', intervalDays:row.intervalDays, warnDays:row.warnDays, expiresAt:null, enabled }
  useEffect(() => {
    setChecked(false)
    formRef.current?.querySelector<HTMLElement>('[data-focus]')?.focus()
  }, [step])
  function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (busy) return
    if (!reviewing) { setStep('policy'); return }
    if (!checked || (runNow && !canRun)) return
    const password = takePassword(event.currentTarget)
    if (runNow) submit('rotationRun', { password })
    else if (generating) {
      // The server checks this exact set against the current bindings before
      // scheduling automatic updates. Never silently approve a new consumer.
      const consumers = links.map(({project,name}) => [project.project, project.env, project.revision, name])
      submit('rotationPolicy', { ...payload, consumers, password })
    } else submit('rotationPolicy', { ...payload, password })
  }
  if (row.provider || row.path.startsWith('/local/managed/openai/')) return <div className="rotation-form stack">
    <div className="rotation-target inset">
      <div className="between wrap"><code>{row.path}</code><span className="version">v{row.version}</span></div>
      <strong>OpenAI · {statusText(row)}</strong>
      <small>{t('Última alteração em {date}', {date:readableDate(row.updated)})}</small>
      {row.enabled && <small>{t('Próximo prazo em {date}', {date:readableDate(row.dueAt)})}</small>}
    </div>
    {row.pendingRevocation && <Notice kind="warning">{t('Revogação pendente')}</Notice>}
    <p>{t('Gerencie esta rotação pelo terminal com {command}.', {command:'vaultcenter-rotate'})}</p>
    <Impact links={links} row={row}/>
    <Timeline row={row}/>
  </div>
  return <form ref={formRef} className="rotation-form stack" autoComplete="off" onSubmit={onSubmit}>
    <div className="rotation-target inset">
      <div className="between wrap"><code>{row.path}</code><span className="version">v{row.version}</span></div>
      <small>{statusText(row)} · {t('Última alteração em {date}', {date:readableDate(row.updated)})}</small>
    </div>
    {!reviewing ? <>
      <label className="check"><input type="checkbox" data-focus checked={enabled} onChange={e=>setEnabled(e.target.checked)}/>
        {t('Ativar agendamento')}</label>
      {enabled && <>
        {row.canGenerate && <Field label={t('Ao atingir o prazo')}>
          <select value={mode} onChange={e=>setMode(e.target.value as RotationRow['mode'])}>
            <option value="remind">{t('Apenas lembrar')}</option>
            <option value="generate">{t('Gerar novo segredo interno')}</option>
          </select>
        </Field>}
        <div className="pair">
          <Field label={t('Intervalo em dias')}>
            <input type="number" min="1" max="365" required value={days} onChange={e=>setDays(e.target.value)}/>
          </Field>
          <Field label={t('Avisar com quantos dias de antecedência?')}>
            <input type="number" min="0" max={Math.max(0,Number(days)-1)} required value={warn} onChange={e=>setWarn(e.target.value)}/>
          </Field>
        </div>
        {mode === 'remind' && <Field label={t('Vencimento no provedor (opcional)')} hint={t('O prazo termina no fim do dia, no horário local.')}>
          <input type="date" min={localDate(today)} max={localDate(lastDate)} value={expires} onChange={e=>setExpires(e.target.value)}/>
        </Field>}
      </>}
      {generating ? <Notice kind="warning">{t('O cofre gera 32 bytes aleatórios em hexadecimal. Reinicie os aplicativos vinculados após cada troca.')}</Notice>
        : <p>{t('Os lembretes não emitem nem revogam chaves no provedor.')}</p>}
      <Timeline row={row}/>
      <Actions busy={busy} label={t('Revisar')} close={close} disabled={!enabled && !row.enabled}>
        {canRun && <button type="button" className="rotation-now" onClick={()=>setStep('run')}>
          <RefreshCw size={14}/>{t('Rotacionar agora')}</button>}
      </Actions>
    </> : <>
      <div className="rotation-summary">
        <h3>{runNow ? t('Rotacionar agora') : !enabled ? t('Desativar agendamento') : generating ? t('Rotação automática') : t('Apenas lembrar')}</h3>
        {enabled && !runNow && <p>{t('A cada {days} dias, com aviso {warn} dias antes.', {days,warn})}</p>}
        {enabled && !runNow && <p>{t('Próximo prazo em {date}', {date:readableDate(nextDue,true)})}</p>}
        {enabled && !runNow && expiresAt && <p>{t('Vencimento em {date}', {date:readableDate(expiresAt,true)})}</p>}
      </div>
      {generating && <Notice kind="warning">{t('O cofre gera 32 bytes aleatórios em hexadecimal. Reinicie os aplicativos vinculados após cada troca.')}</Notice>}
      <Impact links={links} row={row}/>
      <label className="check"><input checked={checked} disabled={busy} type="checkbox" required onChange={e=>setChecked(e.target.checked)}/>
        {t('Conferi a chave e o efeito desta alteração.')}</label>
      <PasswordField busy={busy}/>
      {error && <Notice kind="error">{error}</Notice>}
      <Actions busy={busy} label={runNow ? t('Confirmar rotação') : t('Salvar política')} close={close} disabled={!checked}>
        <button type="button" onClick={()=>setStep('edit')} disabled={busy}>{t('Voltar')}</button>
      </Actions>
    </>}
  </form>
}

// Pin the key selected before opening the dialog. Never retarget a review if
// the inventory changes underneath it while a scheduler tick is running.
export function RotationModal({ entry, scope, close }: {entry: Key; scope: Scope; close: () => void}) {
  const [target, setTarget] = useState<ReviewTarget>()
  const { busy, run, error } = useTask()
  const workspace = scope.ws.workspace
  useEffect(() => {
    void run(async () => {
      const [rows, projects] = await Promise.all([
        rpc<RotationRow[]>('rotationList', {workspace}),
        rpc<Project[]>('projects', {workspace}),
      ])
      const current = rows.find(r=>r.path === entry.path && r.version === entry.version)
      if (!current) throw new Error(t('Atualize os dados para consultar a rotação.'))
      setTarget({row:current,links:bindingsFor(projects, current.path)})
    })
  }, [])
  function submit(action: 'rotationPolicy' | 'rotationRun', data: object) {
    void run(async () => {
      await rpc(action, {workspace, path:entry.path, version:entry.version, ...data})
      close()
      await scope.refresh(action === 'rotationPolicy' ? t('Política atualizada') : t('Chave renovada'))
    })
  }
  return <Modal title={t('Rotação e alertas')} busy={busy} close={close} wide>
    {target ? <RotationForm {...target} busy={busy} submit={submit} close={close} error={error}/> :
      error ? <Notice kind="error">{error}</Notice> : <Loader>{t('Consultando o cofre…')}</Loader>}
  </Modal>
}
