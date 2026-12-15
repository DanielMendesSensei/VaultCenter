import { expect, test, type Page } from '@playwright/test'

// This fixture implements only the Tauri boundary. Never touch a real vault.
async function mount(page: Page) {
  await page.addInitScript(() => {
    const now = Math.floor(Date.now()/1000)
    const local = {workspace:'local',local:true,profile:'',prefix:'/local/',region:'',account:'',demo:false}
    const base = {updated:now,version:2,enabled:false,canGenerate:false,mode:'remind',
      intervalDays:90,warnDays:7,dueAt:now+90*86400,expiresAt:null,status:'ok',events:[]}
    const rows = [
      {...base,path:'/local/a/external_key',updated:now-120*86400,status:'due'},
      {...base,path:'/local/b/internal_service_token',canGenerate:true,enabled:true,mode:'generate',status:'soon'},
      {...base,path:'/local/c/api_key',status:'expired',enabled:true,expiresAt:now-86400},
      {...base,path:'/local/d/internal_service_token',canGenerate:true,mode:'generate',enabled:true,status:'blocked'},
      {...base,path:'/local/e/fresh_key'},
      {...base,path:'/local/managed/openai/example',provider:'openai',pendingRevocation:true,enabled:true,
        events:[{time:now,action:'verified',ok:true,fromVersion:1,toVersion:2}]},
    ]
    const fixture = {commands:[] as string[], saved:{} as Record<string,unknown>, stale:false, extraConsumer:false,
      clearAlert:()=>{rows[0].status='ok'; window.dispatchEvent(new Event('focus'))}}
    const bridge = {invoke:async (_cmd:string,{action,data}:{action:string;data:Record<string,unknown>})=>{
      fixture.commands.push(action)
      switch (action) {
        case 'activity':
        case 'session': return {configured:true,locked:false}
        case 'workspaces': return [local]
        case 'pendingRequests': return []
        case 'takeReviewSignal': return null
        case 'list': return rows.map(({path,version,updated})=>({path,version,updated}))
        case 'projects': return (fixture.extraConsumer ? [rows[1], rows[5], rows[1]] : [rows[1], rows[5]]).map((row,i)=>({
          project:'consumer-'+i,env:'dev',dir:'/example',bindings:{ACCESS:row.path},versions:{ACCESS:1},
          commands:[],grantExpiries:[],revision:'fixture',
        }))
        case 'history': return [2,1].map(version=>({path:data.path,version,updated:now}))
        case 'rotationList': {
          if (JSON.stringify(data)!==JSON.stringify({workspace:'local'})) throw 'Escopo inesperado'
          return rows.map(row=>({...row,version:fixture.stale ? row.version+1 : row.version}))
        }
        case 'rotationPolicy':
        case 'rotationRun': {
          const {password,...payload}=data
          if (password!=='test-only') throw 'Senha incorreta.'
          if (fixture.stale || data.version !== 2 || data.workspace !== 'local') throw 'Versão inválida.'
          if (data.mode==='generate' && data.path===rows[1].path) {
            const expected=[['consumer-0','dev','fixture','ACCESS']]
            if (fixture.extraConsumer) expected.push(['consumer-2','dev','fixture','ACCESS'])
            if (JSON.stringify(payload.consumers)!==JSON.stringify(expected)) throw 'Vínculos alterados.'
          }
          fixture.saved=payload
          if (action === 'rotationRun') {
            if (data.path !== rows[1].path || Object.keys(payload).sort().join()!=='path,version,workspace') throw 'Destino inválido.'
            rows[1].version++
            rows[1].status='ok'
          } else {
            const row=rows.find(r=>r.path===data.path)
            if (!row) throw 'Destino inválido.'
            Object.assign(row,payload,{status:'ok'})
          }
          return {ok:true}
        }
        default: throw 'Operação inesperada'
      }
    }}
    Object.assign(window,{rotationFixture:fixture,__TAURI_INTERNALS__:bridge})
  })
  await page.goto('/')
  await expect(page.getByRole('button',{name:'Rotação e alertas'})).toBeVisible()
}

declare global {
  interface Window {
    rotationFixture: {commands:string[];saved:Record<string,unknown>;stale:boolean;extraConsumer:boolean;clearAlert:()=>void}
  }
}

const button=(page:Page,name:string)=>page.getByRole('button',{name,exact:true})
const saved=(page:Page)=>page.evaluate(()=>window.rotationFixture.saved)

async function open(page:Page,path:string) {
  await page.locator('.inventory-list > button').filter({hasText:path}).click()
  await button(page,'Rotação e alertas').click()
  const dialog=page.getByRole('dialog')
  await expect(dialog.getByText(path,{exact:true})).toBeVisible()
  expect(await dialog.evaluate(el=>el.scrollWidth<=el.clientWidth+1)).toBeTruthy()
  return dialog
}

test('rotation alerts filter the inventory and never offer generation for provider keys',async({page})=>{
  await mount(page)
  await button(page,'Alertas de rotação · 5').click()
  await expect(page.locator('.inventory-list > button')).toHaveCount(5)
  await expect(page.locator('.inventory-list')).toContainText('Chave vencida')
  await expect(page.locator('.inventory-list')).toContainText('Rotação suspensa')
  await expect(page.locator('.inventory-list')).not.toContainText('fresh_key')
  const dialog=await open(page,'/local/a/external_key')
  await dialog.getByLabel('Ativar agendamento').check()
  await expect(dialog.getByRole('combobox')).toHaveCount(0)
  await dialog.getByLabel('Intervalo em dias').fill('7')
  await button(page,'Revisar').click()
  await expect(dialog.locator('input[type=password]')).toHaveCount(0)
  await dialog.getByLabel(/Avisar com/).fill('2')
  const date=await page.evaluate(()=>{
    const d=new Date()
    d.setDate(d.getDate()+3)
    return [d.getFullYear(),String(d.getMonth()+1).padStart(2,'0'),String(d.getDate()).padStart(2,'0')].join('-')
  })
  await dialog.locator('input[type=date]').fill(date)
  await button(page,'Revisar').click()
  await expect(dialog).toContainText('A cada 7 dias, com aviso 2 dias antes.')
  await expect(button(page,'Salvar política')).toBeDisabled()
  await dialog.getByRole('checkbox').check()
  await dialog.getByLabel('Senha local').fill('invalid')
  await button(page,'Salvar política').click()
  await expect(dialog.getByRole('alert')).toHaveText('Senha incorreta.')
  await expect(dialog.getByLabel('Senha local')).toHaveValue('')
  await dialog.getByLabel('Senha local').fill('test-only')
  await button(page,'Salvar política').click()
  await expect(dialog).toHaveCount(0)
  const expiresAt=await page.evaluate(date=>Math.floor(new Date(date+'T23:59:59').getTime()/1000),date)
  expect(await saved(page)).toEqual({workspace:'local',path:'/local/a/external_key',version:2,
    mode:'remind',enabled:true,intervalDays:7,warnDays:2,expiresAt})
  expect(await page.evaluate(()=>JSON.stringify([sessionStorage,localStorage,document.body.innerText]))).not.toContain('test-only')
})

test('a refresh removing the selected alert cannot retarget an open key dialog',async({page})=>{
  await mount(page)
  await button(page,'Alertas de rotação · 5').click()
  await button(page,'Copiar chave').click()
  const dialog=page.getByRole('dialog')
  await expect(dialog).toContainText('/local/a/external_key')
  await page.evaluate(()=>window.rotationFixture.clearAlert())
  await expect(page.locator('.inventory-list > button')).toHaveCount(4)
  await expect(page.locator('.key-head code')).toHaveText('/local/b/internal_service_token')
  await expect(dialog).toContainText('/local/a/external_key')
  await page.keyboard.press('Escape')
  expect(await page.evaluate(()=>window.rotationFixture.commands)).not.toContain('copy')
})

test('internal rotation requires impact review and reauthentication, then refreshes the version',async({page})=>{
  await mount(page)
  const dialog=await open(page,'/local/b/internal_service_token')
  await expect(dialog.getByRole('combobox')).toHaveValue('generate')
  await expect(dialog.locator('input[type=date]')).toHaveCount(0)
  await button(page,'Rotacionar agora').click()
  await expect(dialog).toContainText('consumer-0')
  await expect(dialog).toContainText('ACCESS')
  await expect(dialog).toContainText('v1 · anterior')
  await expect(dialog).toContainText('Reinicie os aplicativos')
  await expect(button(page,'Confirmar rotação')).toBeDisabled()
  await dialog.getByRole('checkbox').check()
  await dialog.getByLabel('Senha local').fill('test-only')
  await button(page,'Confirmar rotação').click()
  await expect(dialog).toHaveCount(0)
  await expect(page.locator('.key-head .version')).toHaveText('v3')
  await expect(page.locator('.branch .stale')).toContainText('v1')
  expect(await saved(page)).toEqual({workspace:'local',path:'/local/b/internal_service_token',version:2})
})

test('managed keys are read-only in the policy and generic version dialogs',async({page})=>{
  await mount(page)
  const dialog=await open(page,'/local/managed/openai/example')
  await expect(dialog).toContainText('Revogação pendente')
  await expect(dialog).toContainText('vaultcenter-rotate')
  await expect(dialog).toContainText('consumer-1')
  await expect(dialog.locator('input,select')).toHaveCount(0)
  await dialog.locator('summary').click()
  await expect(dialog).toContainText('Nova credencial validada')
  await page.keyboard.press('Escape')
  await expect(button(page,'Trocar chave')).toHaveCount(0)
  await button(page,'Histórico').click()
  await expect(dialog.getByText('v1',{exact:true})).toBeVisible()
  await expect(dialog.getByRole('button',{name:/Restaurar/})).toHaveCount(0)
  expect(await saved(page)).toEqual({})
})

test('switching an internal key to automatic rotation discards the reminder expiry',async({page})=>{
  await mount(page)
  const dialog=await open(page,'/local/b/internal_service_token')
  await dialog.getByRole('combobox').selectOption('remind')
  await expect(button(page,'Rotacionar agora')).toHaveCount(0)
  const date=await dialog.locator('input[type=date]').getAttribute('max')
  await dialog.locator('input[type=date]').fill(date!)
  await dialog.getByRole('combobox').selectOption('generate')
  await dialog.getByLabel('Intervalo em dias').fill('15')
  await expect(button(page,'Rotacionar agora')).toHaveCount(0)
  await button(page,'Revisar').click()
  await expect(dialog).toContainText('Rotação automática')
  await dialog.getByRole('checkbox').check()
  await dialog.getByLabel('Senha local').fill('test-only')
  await button(page,'Salvar política').click()
  await expect(dialog).toHaveCount(0)
  expect(await saved(page)).toEqual({workspace:'local',path:'/local/b/internal_service_token',version:2,
    mode:'generate',enabled:true,intervalDays:15,warnDays:7,expiresAt:null,
    consumers:[['consumer-0','dev','fixture','ACCESS']]})
})

test('automatic rotation submits only the bindings shown during review',async({page})=>{
  await mount(page)
  await page.evaluate(()=>{window.rotationFixture.extraConsumer=true})
  const dialog=await open(page,'/local/b/internal_service_token')
  await button(page,'Revisar').click()
  await expect(dialog).toContainText('consumer-2')
  await page.evaluate(()=>{window.rotationFixture.extraConsumer=false})
  await dialog.getByRole('checkbox').check()
  await dialog.getByLabel('Senha local').fill('test-only')
  await button(page,'Salvar política').click()
  await expect(dialog.getByRole('alert')).toHaveText('Vínculos alterados.')
  await expect(dialog.getByLabel('Senha local')).toHaveValue('')
  expect(await saved(page)).toEqual({})
})

test('an expired reminder can be disabled without re-entering an old date',async({page})=>{
  await mount(page)
  const dialog=await open(page,'/local/c/api_key')
  await dialog.getByLabel('Ativar agendamento').uncheck()
  await button(page,'Revisar').click()
  await expect(dialog).toContainText('Desativar agendamento')
  await dialog.getByRole('checkbox').check()
  await dialog.getByLabel('Senha local').fill('test-only')
  await button(page,'Salvar política').click()
  await expect(dialog).toHaveCount(0)
  expect(await saved(page)).toEqual({workspace:'local',path:'/local/c/api_key',version:2,
    mode:'remind',enabled:false,intervalDays:90,warnDays:7,expiresAt:null})
})

test('blocked rotations cannot run; stale policy snapshots fail closed',async({page})=>{
  await mount(page)
  const dialog=await open(page,'/local/d/internal_service_token')
  await expect(dialog).toContainText('Rotação suspensa')
  await expect(button(page,'Rotacionar agora')).toHaveCount(0)
  await dialog.getByLabel('Ativar agendamento').uncheck()
  await button(page,'Revisar').click()
  await expect(dialog).toContainText('Desativar agendamento')
  await page.keyboard.press('Escape')
  await page.evaluate(()=>{window.rotationFixture.stale=true})
  await button(page,'Rotação e alertas').click()
  await expect(dialog.getByRole('alert')).toContainText('Atualize os dados')
  await expect(dialog.locator('input,select')).toHaveCount(0)
  expect(await saved(page)).toEqual({})
  expect(await page.evaluate(()=>window.rotationFixture.commands.filter(a=>['rotationRun','rotationPolicy','reveal','copy'].includes(a)))).toEqual([])
})
