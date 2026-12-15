import { expect, test, type Page } from '@playwright/test'

// Only the browser-to-Rust boundary is simulated. No AWS login, disk access,
// OS clipboard, real credentials or subprocesses are needed for this suite.
type Scenario = 'first' | 'locked' | 'ready' | 'offline' | 'empty' | 'expired'

declare global {
  interface Window { simulatedCalls: string[] }
}

async function open(page: Page, scenario: Scenario) {
  await page.addInitScript(mode => {
    const demo = {workspace:'demo',profile:'demo',prefix:'/demo/',account:'000000000000',region:'us-east-1',demo:true}
    const personal = {workspace:'personal',profile:'example',prefix:'/personal',account:'000000000001',region:'us-east-1',demo:false}
    const second = {...personal,workspace:'second',prefix:'/second',account:'000000000002'}
    const path = '/demo/shared/openai'
    const projects = ['transcritor','capas'].map((project,index) => {
      const name = index ? 'IMAGE_PROVIDER_KEY' : 'OPENAI_API_KEY'
      return {project,dir:'/demo/'+project,env:'dev',commands:[['simular']],bindings:{[name]:path},versions:{[name]:1}}
    })
    let version = 1
    let first = mode === 'first'
    let locked = first || mode === 'locked'
    let offline = mode === 'offline'
    const registered = first ? [] : [personal,second]
    const calls: string[] = []
    const bridge = {
      invoke: async (cmd: string, {action,data}: {action:string; data:Record<string,unknown>}) => {
        if (cmd !== 'dispatch') throw 'Comando indisponível'
        calls.push(action)
        switch(action) {
          case 'session': return {configured:!first,locked}
          case 'activity': return {locked}
          case 'setup': first=false;locked=false;return {locked}
          case 'unlock': throw 'Senha incorreta. Aguarde um momento e tente novamente.'
          case 'lock': locked=true;return {locked}
          case 'profiles': return ['example']
          case 'identify': return {account:personal.account}
          case 'workspaces': return registered
          case 'addWorkspace': return data.demo ? demo : data
          case 'list': {
            if (offline) { offline=false; throw 'Confira a conexão com a AWS.' }
            if (mode === 'empty') return []
            const selectedPath = data.workspace === 'demo' ? path : '/'+data.workspace+'/service'
            return [{path:selectedPath,version,updated:1700000000}]
          }
          case 'projects': return data.workspace === 'demo' ? projects : []
          case 'save': {
            if (data.workspace !== 'demo' || data.expectedVersion !== version || data.value !== 'demo') throw 'Troca inesperada'
            return {version:++version}
          }
          case 'history': return Array.from({length:version},(_,i) => ({path,version:i+1,updated:1700000000}))
          case 'restore': return {version:++version}
          case 'run': {
            const project = projects.find(p => p.project === data.project)
            if (!project || !data.quiet) throw 'Execução inesperada'
            project.versions[Object.keys(project.bindings)[0]]=version
            return {code:0}
          }
          case 'doctor': return {ok:true,missing:[],outdated:[]}
          case 'audit': return [{time:1700000000,action:'save',target:path,ok:true}]
          case 'preview': return [
            {name:'FIRST_KEY',duplicateOf:null,sensitive:true},
            {name:'SECOND_KEY',duplicateOf:'FIRST_KEY',sensitive:true}
          ]
          case 'reveal':
            if (mode === 'expired') { locked=true;throw 'VaultCenter bloqueado.' }
            return {value:'EXAMPLE_VALUE_FOR_TEST_ONLY'}
          default: throw 'Ação inesperada'
        }
      }
    }
    Object.assign(window, {__TAURI_INTERNALS__:bridge, simulatedCalls:calls})
  }, scenario)
  await page.goto('/')
}

const button = (page: Page,name:string) => page.getByRole('button',{name,exact:true})
const calls = (page: Page) => page.evaluate(() => window.simulatedCalls)

async function layout(page: Page) {
  const oversize = await page.evaluate(() => [document.documentElement,...document.querySelectorAll('main,.shell,.page,.inventory,.entry-grid,dialog,.branch')]
    .filter(el => el.scrollWidth > el.clientWidth + 2).map(el => el.className || el.nodeName))
  expect(oversize).toEqual([])
}

test('first use, isolated demo, rotation and independent restarts', async ({page}) => {
  await open(page,'first')
  await expect(page.getByRole('heading',{name:'Crie sua senha local'})).toBeVisible()
  await layout(page)
  await button(page,'Experimentar com dados de exemplo').click()
  await expect(page.locator('.branch .current')).toHaveCount(2)
  await expect(button(page,'Revelar chave')).toHaveCount(0)
  await button(page,'Simular troca').click()
  await expect(page.locator('.branch .stale')).toHaveCount(2)
  await button(page,'Reiniciar').first().click()
  await expect(page.locator('.branch .current')).toHaveCount(1)
  await expect(page.locator('.branch .stale')).toHaveCount(1)
  await layout(page)
  await button(page,'Histórico').click()
  await button(page,'Restaurar').click()
  await button(page,'Restaurar v1').click()
  await expect(page.locator('.key-head .version')).toHaveText('v3')
  await button(page,'Projetos').click()
  await button(page,'Verificar').click()
  await expect(page.getByText('Vínculos conferidos.')).toBeVisible()
  await button(page,'Atividade').click()
  await expect(page.getByText('Gravação de chave')).toBeVisible()
  const invoked = await calls(page)
  expect(invoked).not.toContain('profiles')
  expect(invoked).not.toContain('setup')
})

test('setup checks the password twice and identifies the profile before connecting', async ({page}) => {
  await open(page,'first')
  await page.locator('[name=password]').fill('example-password-one')
  await page.locator('[name=confirm]').fill('example-password-two')
  await button(page,'Criar senha e continuar').click()
  await expect(page.getByText(/não coincidem/)).toBeVisible()
  expect(await calls(page)).not.toContain('setup')
  await page.locator('[name=confirm]').fill('example-password-one')
  await button(page,'Criar senha e continuar').click()
  await button(page,'Verificar conta').click()
  await expect(page.getByText(/verificada pelo perfil/)).toBeVisible()
  await layout(page)
  expect(await calls(page)).not.toContain('addWorkspace')
  await expect(page.getByPlaceholder('/projeto/dev')).toHaveValue('')
  await page.getByPlaceholder('/projeto/dev').fill('/personal')
  await button(page,'Conectar cofre').click()
  await expect(page.getByRole('heading',{name:'Chaves'})).toBeVisible()
})

test('a wrong password clears the input and leaves accounts hidden', async ({page}) => {
  await open(page,'locked')
  const input = page.locator('[name=password]')
  await input.fill('wrong-password')
  await button(page,'Desbloquear').click()
  await expect(page.getByText(/Senha incorreta/)).toBeVisible()
  await expect(input).toHaveValue('')
  expect(await calls(page)).not.toContain('workspaces')
})

test('a failed read can be retried and switching profiles clears the previous paths', async ({page}) => {
  await open(page,'offline')
  await expect(page.getByText(/Confira a conexão/)).toBeVisible()
  await button(page,'Tentar novamente').click()
  await expect(page.getByText('/personal/service',{exact:true}).first()).toBeVisible()
  await button(page,'Escolher cofre').click()
  await page.getByRole('dialog').getByText('second',{exact:true}).click()
  await expect(page.getByText('/second/service',{exact:true}).first()).toBeVisible()
  await expect(page.getByText('/personal/service',{exact:true})).toHaveCount(0)
})

test('an empty vault offers creation without implying a failed read', async ({page}) => {
  await open(page,'empty')
  await expect(page.getByText('Seu cofre está vazio')).toBeVisible()
  await button(page,'Criar chave').click()
  await expect(page.locator('dialog input[type=password]')).toHaveCount(1)
  await button(page,'Cancelar').click()
  expect(await calls(page)).not.toContain('save')
})

test('the import preview is opt-in and can reuse an equal value without writing', async ({page}) => {
  await open(page,'ready')
  await button(page,'Importar .env').click()
  await page.getByPlaceholder('meu-app').fill('project')
  await page.locator('dialog input.mono').first().fill('/example')
  await page.getByLabel('Arquivo .env',{exact:true}).fill('/example/.env')
  await button(page,'Ver prévia').click()
  await expect(button(page,'Importar seleção (0)')).toBeDisabled()
  await page.locator('dialog input[type=checkbox]').first().check()
  await page.locator('dialog input[type=checkbox]').last().check()
  await button(page,'Usar o caminho de FIRST_KEY').click()
  await expect(page.getByLabel('Destino de SECOND_KEY')).toHaveValue(await page.getByLabel('Destino de FIRST_KEY').inputValue())
  await layout(page)
  await button(page,'Cancelar').click()
  expect(await calls(page)).not.toContain('import')
})

for (const mode of ['ready','expired'] as const) {
  test('reveal is cleared on blur or blocked after session expiry (' + mode + ')', async ({page}) => {
    await open(page,mode)
    await button(page,'Revelar chave').click()
    await page.locator('dialog input[type=password]').fill('simulated-password')
    await button(page,'Revelar por 15 s').click()
    const revealed = page.getByText('EXAMPLE_VALUE_FOR_TEST_ONLY')
    if (mode === 'ready') {
      await expect(revealed).toBeVisible()
      await page.evaluate(() => window.dispatchEvent(new Event('blur')))
    } else {
      await expect(page.getByText('Desbloqueie seu cofre')).toBeVisible()
    }
    await expect(revealed).toHaveCount(0)
    expect(await page.evaluate(() => JSON.stringify(localStorage))).not.toContain('EXAMPLE_VALUE_FOR_TEST_ONLY')
  })
}
