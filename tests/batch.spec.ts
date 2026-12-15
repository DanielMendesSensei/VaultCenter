import { expect, test, type Page } from '@playwright/test'

const id = '11111111-2222-4333-8444-555555555555'
const widget = (page:Page, detail=id) => page.evaluate(detail => {
  window.dispatchEvent(new CustomEvent('vaultcenter-review',{detail}))
}, detail)

async function fixture(page:Page, locked=false) {
  await page.addInitScript(({id,locked}) => {
    const w = {workspace:'local',local:true,demo:false,prefix:'/local/',profile:'',region:'',account:''}
    const now = Math.floor(Date.now()/1000)
    const entry = (id:string,project:string) => ({id,project,kind:'import',workspace:'local',dir:'/demo/'+project,
      env:'dev',newProject:true,revision:'new:'+id,created:now,expires:now+900})
    let inbox = [
      entry('ambiguous','tools'),entry(id,'server'),entry('other','server'),
      {...entry('link','frontend'),kind:'bind',name:'CLERK_SECRET_KEY',reference:'/local/server/dev/clerk_secret_key'},
      {...entry('22222222-2222-4333-8444-555555555555','unbound'),kind:'bind',name:'SERVICE_KEY'},
      {...entry('skip','live'),env:'prod'}, {...entry('save','save'),kind:'save',name:'EXTERNAL_KEY'}
    ]
    const calls:string[] = []
    const reviewed:{id:string;names:string[]}[][] = []
    let fail=false
    let partial=false
    window.addEventListener('fixture:remove',()=>{inbox=inbox.filter(i=>i.id!==id)})
    window.addEventListener('fixture:fail',()=>{fail=true})
    window.addEventListener('fixture:partial',()=>{partial=true})
    Object.assign(window,{batchFixture:{calls,reviewed},__TAURI_INTERNALS__:{
      invoke:async (cmd:string,{action,data}:{action:string;data:any})=>{
        if (cmd!=='dispatch') throw 'unexpected'
        calls.push(action)
        switch(action) {
          case 'session':return {locked,configured:true}
          case 'unlock':locked=false;return {locked:false}
          case 'takeReviewSignal':case 'activity':return null
          case 'workspaces':return [w]
          case 'list':case 'projects':return []
          case 'pendingRequests':return inbox
          case 'chooseFile':return data.dir+'/changed.env'
          case 'previewBatch':
            if (locked || data.password || data.workspace!=='local') throw 'Bad preview'
            return {items:data.items.map((row:{id:string;file?:string})=>{
              if (!['link','ambiguous',id].includes(row.id)) throw 'Out of scope'
              if (row.id==='ambiguous'&&!row.file) return {id:row.id,needsFile:true,rows:[],candidates:['/demo/tools/bot.env','/demo/tools/other.env']}
              const file=row.file ?? '/demo/server/.env'
              const prep={id:row.id,previewId:'token-'+row.id}
              if (row.id==='link') return {...prep,rows:[{name:'CLERK_SECRET_KEY',defaultPath:'/local/server/dev/clerk_secret_key',suggested:true}]}
              const name = row.id===id ? 'SERVICE_TOKEN' : 'BOT_TOKEN'
              return {...prep,file,rows:[
                {name,suggested:true,defaultPath:'/local/demo/dev/'+name.toLowerCase()},
                {name:'PUBLIC_FIELD',suggested:false,defaultPath:'/local/demo/dev/public_field'},
                {name:'MFA_SECRET',suggested:false,blocked:true,defaultPath:'/local/demo/dev/mfa_secret'},
                {name:'ALREADY_USED',suggested:false,bound:true,defaultPath:'/local/demo/dev/already_used'}
              ]}
            })}
          case 'approveBatch':
            if (locked || data.password!=='SYNTHETIC_PASSWORD' || data.workspace!=='local') throw 'Bad confirmation'
            if ((document.querySelector('input[name=password]') as HTMLInputElement)?.value) throw 'Password not cleared'
            const items = data.items.map((r:any)=>{
              if (r.previewId!=='token-'+r.id || ('file' in r)===(r.id==='link')) throw 'Bad review'
              return {id:r.id,names:Object.keys(r.bindings)}
            })
            reviewed.push(items)
            if(fail) throw 'Canceled'
            const results = items.map((r:{id:string;names:string[]},index:number)=>({
              id:r.id,status:partial && index===1?'failed':'approved',count:r.names.length
            }))
            inbox=inbox.filter(p=>!results.some((r:{id:string;status:string})=>r.id===p.id&&r.status==='approved'))
            return {results}
          default:throw 'Unexpected operation'
        }
      }
    }})
  },{id,locked})
  await page.goto('/')
  await expect(page.getByRole('heading',{level:1})).toBeVisible()
}

const state=(page:Page)=>page.evaluate(()=>(window as any).batchFixture)
const choose=(page:Page)=>page.getByRole('button',{name:/Selecionar sugestões/}).click()
const advance=(page:Page)=>page.getByRole('dialog').getByRole('button',{name:/^Revisar \(/}).click()
const consent=async(page:Page)=>{
  await page.getByLabel('Conferi os projetos, os arquivos e os vínculos selecionados.').check()
  await page.getByLabel('Senha local').fill('SYNTHETIC_PASSWORD')
}

test('a local review waits for unlock, selects explicit projects and sends only reviewed rows', async({page})=>{
  await fixture(page,true)
  await widget(page)
  expect((await state(page)).calls).not.toContain('previewBatch')
  await page.getByLabel('Senha local').fill('SYNTHETIC_UNLOCK')
  await page.getByRole('button',{name:'Desbloquear',exact:true}).click()
  const dialog=page.getByRole('dialog')
  await expect(dialog).toHaveAccessibleName('Revisar lote')
  await expect(dialog.locator('.batch-project')).toHaveCount(3)
  await expect(dialog.locator('.targeted')).toContainText('server')
  await expect(dialog.getByRole('button',{name:'Revisar (0)'})).toBeDisabled()
  await dialog.getByRole('button',{name:'/demo/tools/bot.env'}).click()
  await expect(dialog.getByText('BOT_TOKEN',{exact:true})).toBeVisible()
  await choose(page)
  await expect(dialog.getByRole('checkbox',{name:'frontend',exact:true})).not.toBeChecked()
  await dialog.getByRole('checkbox',{name:'frontend',exact:true}).check()
  await dialog.getByRole('button',{name:/Mostrar todas/}).first().click()
  await expect(dialog.getByRole('checkbox',{name:/MFA_SECRET/})).toBeDisabled()
  await expect(dialog.getByRole('checkbox',{name:/ALREADY_USED/})).toBeDisabled()
  await expect(dialog.getByRole('checkbox',{name:/PUBLIC_FIELD/})).not.toBeChecked()
  await advance(page)
  await expect(dialog.getByRole('button',{name:'Aprovar lote'})).toBeDisabled()
  await consent(page)
  await dialog.getByRole('button',{name:'Voltar',exact:true}).click()
  await advance(page)
  await expect(dialog.getByLabel('Senha local')).toHaveValue('')
  await expect(dialog.getByRole('button',{name:'Aprovar lote'})).toBeDisabled()
  await consent(page)
  await dialog.getByRole('button',{name:'Aprovar lote'}).click()
  await expect(dialog).toHaveAccessibleName('Resultado')
  expect((await state(page)).reviewed).toEqual([[{id,names:['SERVICE_TOKEN']},{id:'ambiguous',names:['BOT_TOKEN']},{id:'link',names:['CLERK_SECRET_KEY']}]])
  expect(await page.evaluate(()=>JSON.stringify([localStorage,sessionStorage,document.body.innerText]))).not.toContain('SYNTHETIC_PASSWORD')
})

test('a widget link without a destination opens only the individual picker',async({page})=>{
  await fixture(page)
  await widget(page,'22222222-2222-4333-8444-555555555555')
  const dialog=page.getByRole('dialog')
  await expect(dialog).toHaveAccessibleName('Vincular chave')
  await expect(dialog.getByLabel('Chave existente')).toHaveValue('')
  expect((await state(page)).calls).not.toContain('previewBatch')
  expect((await state(page)).reviewed).toHaveLength(0)
})

test('manual batch, changed file, expired request and widget events cannot silently change the selection',async({page})=>{
  await fixture(page)
  await widget(page,'dddddddd-cccc-4aaa-89ab-cccccccccccc')
  await page.getByRole('button',{name:'Pedidos da IA',exact:true}).click()
  await page.getByRole('button',{name:/Revisar lote/}).click()
  await choose(page)
  const dialog=page.getByRole('dialog')
  await dialog.getByRole('button',{name:/server/}).click()
  await dialog.getByRole('button',{name:'Trocar arquivo'}).click()
  await expect(dialog.getByText('/demo/server/changed.env')).toBeVisible()
  await expect(dialog.getByRole('button',{name:'Revisar (0)'})).toBeDisabled()
  await choose(page)
  await advance(page)
  await consent(page)
  await widget(page)
  await expect(dialog.getByLabel('Senha local')).toHaveValue('SYNTHETIC_PASSWORD')
  await page.evaluate(()=>{window.dispatchEvent(new Event('fixture:remove'));window.dispatchEvent(new Event('focus'))})
  await expect(dialog.getByText(/Este pedido expirou/)).toBeVisible()
  await expect(dialog.getByLabel('Senha local')).toHaveCount(0)
  expect((await state(page)).reviewed).toHaveLength(0)
})

test('one-shot confirmation handles cancellation and requires another preview',async({page})=>{
  await fixture(page)
  await widget(page)
  await choose(page)
  await advance(page)
  await consent(page)
  await page.evaluate(()=>window.dispatchEvent(new Event('fixture:fail')))
  await page.getByRole('button',{name:'Aprovar lote'}).click()
  await expect(page.getByRole('dialog').getByText('Canceled')).toBeVisible()
  await page.getByRole('button',{name:'Refazer prévia'}).click()
  await expect(page.getByRole('button',{name:'Revisar (0)'})).toBeDisabled()
  expect((await state(page)).calls.filter((a:string)=>a==='previewBatch')).toHaveLength(2)
  expect((await state(page)).reviewed).toHaveLength(1)
})

test('a subset keeps omitted projects visible without submitting them',async({page})=>{
  await fixture(page)
  await widget(page)
  await choose(page)
  await advance(page)
  const dialog=page.getByRole('dialog')
  await expect(dialog.getByText(/Não processado.*tools.*frontend/)).toBeVisible()
  await consent(page)
  await dialog.getByRole('button',{name:'Aprovar lote'}).click()
  await expect(dialog).toHaveAccessibleName('Resultado')
  await expect(dialog.getByText(/Projetos · 1\/3/)).toBeVisible()
  await expect(dialog.getByText('Não processado',{exact:true})).toHaveCount(2)
  expect((await state(page)).reviewed).toEqual([[{id,names:['SERVICE_TOKEN']}]])
})

test('partial failures report each status and never replay the batch',async({page})=>{
  await fixture(page)
  await widget(page)
  await choose(page)
  await page.getByRole('dialog').getByRole('checkbox',{name:'frontend',exact:true}).check()
  await advance(page)
  await consent(page)
  await page.evaluate(()=>window.dispatchEvent(new Event('fixture:partial')))
  await page.getByRole('button',{name:'Aprovar lote'}).click()
  const dialog=page.getByRole('dialog')
  await expect(dialog).toHaveAccessibleName('Resultado')
  await expect(dialog.getByText('Falhou')).toBeVisible()
  await expect(dialog.getByText(/Concluído/)).toBeVisible()
  await dialog.getByRole('button',{name:'Voltar aos pedidos'}).click()
  expect((await state(page)).reviewed).toHaveLength(1)
})
