import { expect, test, type Page } from '@playwright/test'
import app from '../package.json' with {type:'json'}
import languages from '../src/locales/languages.json' with {type:'json'}
import arabic from '../src/locales/ar.json' with {type:'json'}

// Only the browser-to-Rust boundary is simulated. No AWS login, disk access,
// OS clipboard, real credentials or subprocesses are needed for this suite.
type Scenario = 'first' | 'locked' | 'ready' | 'offline' | 'empty' | 'expired' | 'keyring' | 'missing' | 'legacy' | 'grants' | 'requests' | 'many-keys'

declare global {
  interface Window { simulatedCalls: string[]; simulatedLanguage: string; simulatedLinks: string[] }
}

async function open(page: Page, scenario: Scenario) {
  await page.addInitScript(mode => {
    const local = {workspace:mode === 'legacy' ? 'local-1' : 'local',local:true,profile:'',prefix:'/local/',region:'',account:'',demo:false}
    const demo = {workspace:'demo',profile:'demo',prefix:'/demo/',account:'000000000000',region:'us-east-1',demo:true}
    const personal = {workspace:'personal',profile:'example',prefix:'/personal',account:'000000000001',region:'us-east-1',demo:false}
    const second = {...personal,workspace:'second',prefix:'/second',account:'000000000002'}
    const path = '/demo/shared/openai'
    const projects = ['transcritor','capas'].map((project,index) => {
      const name = index ? 'IMAGE_PROVIDER_KEY' : 'OPENAI_API_KEY'
      return {project,dir:'/demo/'+project,env:'dev',commands:[['simular']],bindings:{[name]:path},versions:{[name]:1},revision:'demo-'+index,grantExpiries:[0]}
    })
    let version = 1
    let first = mode === 'first'
    let locked = first || mode === 'locked'
    let offline = mode === 'offline'
    const registered = mode === 'missing' ? [personal] : first ? [local] : mode === 'legacy' ? [{...personal,workspace:'local'},local] : [local,personal,second]
    const project = {project:'project',env:'dev',dir:'/example',revision:'rev-1',bindings:{FIRST:'/local/service',SECOND:'/local/other'},versions:{},grantExpiries:[] as number[],commands:[] as string[][]}
    let unavailable = mode === 'keyring'
    let empty = first || mode === 'empty'
    let localPath = '/local/service'
    const now = Math.floor(Date.now()/1000)
    const request = {workspace:local.workspace,project:project.project,env:project.env,dir:project.dir,
      revision:project.revision,created:now,expires:now+900}
    const prefix = '/local/project/dev/'
    let inbox = mode === 'requests' ? [
      {...request,id:'new',kind:'generate',name:'SESSION_KEY',defaultPath:prefix+'session_key',newProject:true},
      {...request,id:'external',kind:'save',name:'SERVICE_TOKEN',defaultPath:prefix+'service_token'},
      {...request,id:'bind',kind:'bind',name:'SHARED_KEY'},
      {...request,id:'fixed',kind:'bind',name:'FIXED_KEY',reference:localPath},
      {...request,id:'file',kind:'import'},
    ] : []
    window.addEventListener('fixture:expire', () => { inbox=[] })
    const calls: string[] = []
    const bridge = {
      invoke: async (cmd: string, {action,data,locale}: {action:string; data:Record<string,unknown>; locale:string}) => {
        if (cmd !== 'dispatch') throw 'Comando indisponível'
        window.simulatedLanguage = locale
        calls.push(action)
        switch(action) {
          case 'openAboutLink':
            if (Object.keys(data).join() !== 'target' || (data.target !== 'source' && data.target !== 'site')) throw 'Link indisponível.'
            window.simulatedLinks.push(data.target)
            return {ok:true}
          case 'session': return {configured:!first,locked}
          case 'activity': return {locked}
          case 'setup': first=false;locked=false;return {locked}
          case 'unlock': throw 'Senha incorreta. Aguarde um momento e tente novamente.'
          case 'lock': locked=true;return {locked}
          case 'profiles': return ['example']
          case 'identify': return {account:personal.account}
          case 'workspaces': return registered
          case 'pendingRequests':
            if (Object.keys(data).join() !== 'workspace' || locked || data.workspace === 'demo') throw 'Consulta inesperada'
            return data.workspace === local.workspace ? inbox : []
          case 'rejectRequest':
            if (data.workspace !== local.workspace || Object.keys(data).sort().join() !== 'id,workspace' || !inbox.some(item => item.id === data.id)) throw 'Recusa inesperada'
            inbox=inbox.filter(item => item.id !== data.id)
            return {id:data.id,status:'rejected'}
          case 'chooseFile':
            if (data.dir !== project.dir) throw 'Diretório de origem inesperado'
            return '/example/.env'
          case 'previewRequest':
            if (data.id !== 'file' || data.workspace !== local.workspace || data.file !== '/example/.env' || data.password !== 'example-local-password' || Object.keys(data).sort().join() !== 'file,id,password,workspace') throw 'Prévia inesperada'
            return [
              {name:'MATCH',sensitive:true,duplicateOf:null,matchPath:localPath,defaultPath:prefix+'match',comparisonLimited:true},
              {name:'NEW_KEY',sensitive:true,duplicateOf:null,matchPath:null,defaultPath:prefix+'new_key'},
              {name:'NEW_ALIAS',sensitive:true,duplicateOf:'NEW_KEY',matchPath:null,defaultPath:prefix+'new_alias'},
              {name:'UNSELECTED',sensitive:false,duplicateOf:null,matchPath:null,defaultPath:prefix+'unselected'},
            ]
          case 'approveRequest': {
            if (data.password !== 'example-local-password') throw 'Senha inválida.'
            const item = inbox.find(r => r.id === data.id)
            if (data.workspace !== local.workspace || !item) throw 'Destino inesperado'
            const expected = {
              new:{SESSION_KEY:prefix+'session_key'}, external:{SERVICE_TOKEN:prefix+'service_token'},
              bind:{SHARED_KEY:localPath},fixed:{FIXED_KEY:localPath},
              file:{MATCH:localPath,NEW_KEY:prefix+'new_key',NEW_ALIAS:prefix+'new_key'},
            }
            if (JSON.stringify(data.bindings) !== JSON.stringify(expected[item.id as keyof typeof expected])) throw 'Vínculos inesperados'
            const fields = ['workspace','id','bindings','password']
            if (item.id === 'file') {
              fields.push('file')
              if (data.file !== '/example/.env') throw 'Arquivo inesperado'
            }
            if (item.id === 'external') {
              fields.push('value')
              if (data.value !== 'EXAMPLE_INPUT_FOR_TEST_ONLY') throw 'Entrada inesperada'
            }
            if (Object.keys(data).sort().join() !== fields.sort().join()) throw 'Campos adicionais'
            inbox=inbox.filter(r => r.id !== data.id)
            return {id:data.id,status:'approved',expires:item.expires,bindings:data.bindings}
          }
          case 'addWorkspace':
            if (data.demo) return demo
            if (data.kmsKeyId !== 'arn:aws:kms:us-east-1:000000000001:key/11111111-2222-3333-4444-555555555555') throw 'Chave KMS inesperada'
            return data
          case 'list': {
            if (data.workspace === local.workspace) {
              if (unavailable) { unavailable=false; throw 'Chaveiro bloqueado.' }
              if (mode === 'many-keys') return Array.from({length:40}, (_, index) => ({
                path: '/local/example-application-' + index + '/development/' +
                  (index % 2 ? 'notifications_signing_key' : 'external_provider_credential_for_background_jobs'),
                version: 1, updated: 1700000000,
              }))
              return empty ? [] : [{path:localPath,version,updated:1700000000}]
            }
            if (offline) { offline=false; throw 'Confira a conexão com a AWS.' }
            const selectedPath = data.workspace === 'demo' ? path : '/'+data.workspace+'/service'
            return [{path:selectedPath,version,updated:1700000000}]
          }
          case 'projects': return data.workspace === 'demo' ? projects : mode === 'grants' ? [project] : []
          case 'backupLocal':
          case 'recoverLocal':
            if (data.workspace !== local.workspace || data.password !== 'example-local-password' || data.passphrase !== 'example-recovery-phrase' || data.file !== undefined) throw 'Cópia inesperada'
            if ((action === 'recoverLocal') !== empty) throw 'O backup exige um cofre vazio para recuperação.'
            empty=false
            return {count:1}
          case 'approve':
            if (data.workspace !== local.workspace || data.password !== 'example-local-password' || data.revision !== project.revision || data.dir !== project.dir || data.ttlMinutes !== 15 || JSON.stringify(data.bindings) !== JSON.stringify(project.bindings) || JSON.stringify(data.command) !== '["pnpm","dev"]') throw 'Aprovação inesperada'
            project.commands = [['pnpm','dev']]
            project.grantExpiries = [Math.floor(Date.now()/1000)+900]
            return {ok:true}
          case 'chooseExport': return '/example/.env.local'
          case 'export':
            if (data.revision !== project.revision || data.password !== 'example-local-password' || data.file !== '/example/.env.local') throw 'Exportação inesperada'
            return {count:2}
          case 'compare':
            if (data.password !== 'example-local-password') throw 'Comparação sem autenticação'
            return {groups:[]}
          case 'save': {
            if (data.workspace === local.workspace && data.path === '/local/shared/service' && data.expectedVersion === 0 && data.value === 'EXAMPLE_INPUT_FOR_TEST_ONLY') {
              empty=false
              localPath=data.path
              return {version:1}
            }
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
            if (mode === 'expired') { locked=true;throw locale === 'en' ? '[VAULTCENTER_LOCKED] VaultCenter is locked.' : 'VaultCenter bloqueado.' }
            return {value:'EXAMPLE_VALUE_FOR_TEST_ONLY'}
          default: throw 'Ação inesperada'
        }
      }
    }
    Object.assign(window, {__TAURI_INTERNALS__:bridge, simulatedCalls:calls, simulatedLinks:[]})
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

test('long paths stay inside their own scrollable inventory rows', async ({page}) => {
  await open(page, 'many-keys')
  const rows = page.locator('.inventory-list > button')
  await expect(rows).toHaveCount(40)
  for (const size of [page.viewportSize()!, {width:1920, height:1080}]) {
    await page.setViewportSize(size)
    await page.evaluate(() => document.fonts.ready)
    const geometry = await rows.evaluateAll(buttons => {
      const list = buttons[0].parentElement!
      const overlap = buttons.filter((button, index) => {
        const box = button.getBoundingClientRect()
        const title = button.querySelector('strong')!.getBoundingClientRect()
        const path = button.querySelector('code')!.getBoundingClientRect()
        const next = buttons[index+1]?.getBoundingClientRect()
        return title.top < box.top || path.bottom > box.bottom || path.right > box.right + 1 ||
          (next && box.bottom > next.top)
      })
      return {overlap:overlap.length, scroll:list.scrollHeight > list.clientHeight,
        fits:list.scrollWidth <= list.clientWidth + 1}
    })
    expect(geometry).toEqual({overlap:0,scroll:true,fits:true})
    await rows.last().click()
    await expect(rows.last()).toHaveAttribute('aria-pressed','true')
    await expect(page.locator('.key-head code')).toHaveText((await rows.last().getAttribute('title'))!)
    await layout(page)
  }
})

test('language selection works before unlock and persists without recording form data', async ({page}) => {
  await open(page, 'locked')
  const select = page.getByRole('combobox', {name:'Idioma'})
  await expect(select.locator('option')).toHaveCount(languages.length + 1)
  await expect(select).toHaveValue('')
  await page.locator('[name=password]').fill('TEST_ONLY_NOT_A_SECRET')
  await select.selectOption('en')
  await expect(page.getByRole('heading', {name:'Unlock your vault'})).toBeVisible()
  await expect(page.locator('html')).toHaveAttribute('lang', 'en')
  await expect(page.locator('html')).toHaveAttribute('dir', 'ltr')
  expect(await page.evaluate(() => JSON.stringify(localStorage))).not.toContain('TEST_ONLY_NOT_A_SECRET')
  await layout(page)
  await page.reload()
  await expect(page.getByRole('combobox', {name:'Language'})).toHaveValue('en')
  await expect(page.locator('[name=password]')).toHaveValue('')
  await expect.poll(() => page.evaluate(() => window.simulatedLanguage)).toBe('en')
  await page.getByRole('combobox', {name:'Language'}).selectOption('')
  await expect(page.locator('html')).toHaveAttribute('lang','pt-BR')
  await expect(page.getByRole('heading', {name:'Desbloqueie seu cofre'})).toBeVisible()
  expect(await page.evaluate(() => localStorage.getItem('vaultcenter-language'))).toBeNull()
})

test('settings, About and localized lock errors use the native boundary', async ({page}) => {
  await open(page, 'expired')
  await button(page, 'Configurações').click()
  await page.getByRole('combobox', {name:'Idioma'}).selectOption('en')
  const about = page.getByRole('region', {name:'About VaultCenter'})
  await expect(about.getByText('Daniel Mendes')).toBeVisible()
  await expect(about).toContainText('Version ' + app.version)
  await expect(about).toContainText('MIT License')
  await expect(about).not.toContainText('Machine translation')
  await button(page,'senseidanielmendes.com').click()
  await button(page,'Source code').click()
  expect(await page.evaluate(() => window.simulatedLinks)).toEqual(['site','source'])
  expect(await page.evaluate(() => window.simulatedLanguage)).toBe('en')
  await layout(page)
  await button(page,'Keys').click()
  await expect(page.locator('.key-head code')).toHaveText('/local/service')
  await expect(page.locator('.updated small').last()).toHaveText(
    await page.evaluate(() => new Intl.DateTimeFormat('en', {dateStyle:'short', timeStyle:'short'}).format(1700000000000)))
  await button(page,'Reveal key').click()
  await page.locator('dialog input[type=password]').fill('simulated-password')
  await button(page,'Reveal for 15 seconds').click()
  await expect(page.getByRole('heading', {name:'Unlock your vault'})).toBeVisible()
  await expect(page.getByRole('dialog')).toHaveCount(0)
  await expect(page.locator('body')).not.toContainText('[VAULTCENTER_LOCKED]')
})

test('an English cross-check keeps a request intact and restores the chosen language on dismissal', async ({page}) => {
  await open(page, 'requests')
  await button(page, 'Configurações').click()
  await page.getByRole('combobox', {name:'Idioma'}).selectOption('ar')
  await expect(page.locator('html')).toHaveAttribute('dir','rtl')
  await expect(page.locator('.about')).toContainText(arabic['Tradução automática. Confira os detalhes antes de aprovar pedidos.'])
  await button(page, arabic['Pedidos da IA']).click()
  await page.getByRole('article').filter({hasText:'SERVICE_TOKEN'}).getByRole('button',{name:arabic['Revisar'], exact:true}).click()
  const dialog = page.getByRole('dialog')
  await dialog.locator('[name=secret]').fill('TEST_ONLY_NOT_A_SECRET')
  await button(page, 'English').click()
  await expect(dialog.getByText('Paste the credential directly here. Its value stays out of the AI conversation.')).toBeVisible()
  await expect(dialog.locator('[name=secret]')).toHaveValue('TEST_ONLY_NOT_A_SECRET')
  await expect(dialog.locator('[name=secret]')).toHaveCount(1)
  await expect(dialog.getByRole('checkbox')).not.toBeChecked()
  await expect(button(page,'Approve request')).toBeDisabled()
  expect(await page.evaluate(() => localStorage.getItem('vaultcenter-language'))).toBe('ar')
  await page.keyboard.press('Escape')
  await expect(page.locator('html')).toHaveAttribute('dir', 'rtl')
  await expect(page.locator('html')).toHaveAttribute('lang', 'ar')
  await expect(dialog).toHaveCount(0)
  expect(await calls(page)).not.toContain('approveRequest')
  expect(await page.evaluate(() => JSON.stringify([localStorage,sessionStorage,document.body.innerText]))).not.toContain('TEST_ONLY_NOT_A_SECRET')
  await layout(page)
})

test('detects the system language by region without persisting a choice', async ({page}) => {
  await page.addInitScript(() => Object.defineProperty(navigator, 'languages', {value:['es-MX','en-US']}))
  await open(page, 'locked')
  await expect(page.getByRole('heading', {name:'Desbloquea tu bóveda'})).toBeVisible()
  await expect(page.locator('html')).toHaveAttribute('lang', 'es')
  await expect(page.locator('.language-picker select')).toHaveValue('')
  expect(await page.evaluate(() => localStorage.getItem('vaultcenter-language'))).toBeNull()
})

test('all bundled languages load offline and use their declared writing direction', async ({page}) => {
  await open(page,'locked')
  const select = page.locator('.language-picker select')
  await expect(select).toBeVisible()
  expect(languages.length).toBe(50)
  const external: string[] = []
  page.on('request', request => {
    if (new URL(request.url()).origin !== new URL(page.url()).origin) external.push(request.url())
  })
  for (const {code,rtl} of languages) {
    await select.selectOption(code)
    await expect(page.locator('html')).toHaveAttribute('lang',code)
    await expect(page.locator('html')).toHaveAttribute('dir',rtl ? 'rtl' : 'ltr')
    await expect(page.locator('.sample code').first()).toHaveText('/local/shared/openai')
    await expect(page.locator('.sample code').first()).toHaveCSS('direction','ltr')
    await layout(page)
  }
  expect(external).toEqual([])
})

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
  expect(invoked).not.toContain('pendingRequests')
})

test('setup opens a local vault and AWS is opt-in with an optional KMS key', async ({page}) => {
  await open(page,'first')
  await page.locator('[name=password]').fill('example-password-one')
  await page.locator('[name=confirm]').fill('example-password-two')
  await button(page,'Criar senha e continuar').click()
  await expect(page.getByText(/não coincidem/)).toBeVisible()
  expect(await calls(page)).not.toContain('setup')
  await page.locator('[name=confirm]').fill('example-password-one')
  await button(page,'Criar senha e continuar').click()
  await expect(page.getByText('Seu cofre está vazio')).toBeVisible()
  await expect(page.locator('.space-picker strong')).toHaveText('Cofre local')
  expect(await calls(page)).not.toContain('profiles')
  await button(page,'Escolher cofre').click()
  await button(page,'Conectar AWS').click()
  await button(page,'Verificar conta').click()
  await expect(page.getByText(/verificada pelo perfil/)).toBeVisible()
  await layout(page)
  expect(await calls(page)).not.toContain('addWorkspace')
  await expect(page.getByPlaceholder('/projeto/dev')).toHaveValue('')
  await page.getByPlaceholder('/projeto/dev').fill('/personal')
  const arn = page.getByPlaceholder('arn:aws:kms:…:key/…')
  await arn.fill('arn:aws:kms:us-east-1:000000000002:key/11111111-2222-3333-4444-555555555555')
  await button(page,'Conectar cofre').click()
  await expect(page.getByText(/ARN completo de uma chave KMS/)).toBeVisible()
  expect(await calls(page)).not.toContain('addWorkspace')
  await arn.fill('arn:aws:kms:us-east-1:000000000001:key/11111111-2222-3333-4444-555555555555')
  await button(page,'Conectar cofre').click()
  await expect(page.locator('.space-picker strong')).toHaveText('example')
  await expect(page.getByText('/example/service',{exact:true}).first()).toBeVisible()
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
  await button(page,'Escolher cofre').click()
  await page.getByRole('dialog').getByText('personal',{exact:true}).click()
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
  await expect(page.getByLabel('Destino de SECOND_KEY')).toHaveValue('/local/project/dev/first_key')
  await expect(page.getByText(/Cofre local neste dispositivo/)).toBeVisible()
  await layout(page)
  await button(page,'Cancelar').click()
  expect(await calls(page)).not.toContain('import')
})

test('keyring failure never silently selects a cloud account or shows an empty vault', async ({page}) => {
  await open(page,'keyring')
  await expect(page.getByText('Chaveiro bloqueado.')).toBeVisible()
  await expect(button(page,'Renovar sessão')).toHaveCount(0)
  await expect(button(page,'Importar .env')).toBeDisabled()
  await expect(button(page,'Criar chave')).toHaveCount(0)
  await button(page,'Tentar novamente').click()
  await expect(page.getByText('Criptografada neste dispositivo')).toBeVisible()
  expect(await calls(page)).not.toContain('profiles')
})

test('missing local configuration does not connect to a pre-existing AWS account', async ({page}) => {
  await open(page,'missing')
  await expect(page.getByText(/Não foi possível localizar o cofre local/)).toBeVisible()
  expect(await calls(page)).not.toContain('list')
})

test('local mode uses the provider flag even when an earlier AWS account is called local', async ({page}) => {
  await open(page,'legacy')
  await expect(page.getByText('Criptografada neste dispositivo')).toBeVisible()
  await button(page,'Escolher cofre').click()
  await page.getByRole('dialog').getByText('local',{exact:true}).click()
  await expect(page.getByText('SecureString')).toBeVisible()
  await button(page,'Configurações').click()
  await expect(button(page,'Criar backup')).toHaveCount(0)
})

test('create a local key offline without persisting its value in WebView storage', async ({page}) => {
  await open(page,'empty')
  await button(page,'Criar chave').click()
  const path = page.locator('dialog input.mono')
  await expect(path).toHaveValue('/local/')
  await path.fill('/local/shared/service')
  await page.locator('dialog input[name=secret]').fill('EXAMPLE_INPUT_FOR_TEST_ONLY')
  await page.getByRole('dialog').getByRole('button',{name:'Criar chave'}).click()
  await expect(page.locator('.key-head code')).toHaveText('/local/shared/service')
  expect(await calls(page)).not.toContain('profiles')
  expect(await page.evaluate(() => JSON.stringify([localStorage,sessionStorage,document.body.innerText]))).not.toContain('EXAMPLE_INPUT_FOR_TEST_ONLY')
})

test('encrypted backup requires a separate matching passphrase and a native file picker', async ({page}) => {
  await open(page,'ready')
  await button(page,'Configurações').click()
  await expect(button(page,'Recuperar backup')).toBeDisabled()
  await button(page,'Criar backup').click()
  await layout(page)
  await page.locator('dialog [name=password]').fill('example-local-password')
  await page.locator('dialog [name=passphrase]').fill('example-local-password')
  await page.locator('dialog [name=confirm]').fill('example-local-password')
  await button(page,'Escolher destino').click()
  await expect(page.getByRole('alert')).toHaveText('Escolha uma frase diferente da senha local.')
  await page.locator('dialog [name=passphrase]').fill('example-recovery-phrase')
  await button(page,'Escolher destino').click()
  await expect(page.getByText(/não coincidem/)).toBeVisible()
  expect(await calls(page)).not.toContain('backupLocal')
  await page.locator('dialog [name=confirm]').fill('example-recovery-phrase')
  await button(page,'Escolher destino').click()
  await expect(page.getByText('Backup criptografado criado com 1 chave.')).toBeVisible()
  expect(await page.evaluate(() => JSON.stringify([localStorage,sessionStorage,document.body.innerText]))).not.toContain('example-recovery-phrase')
})

test('recover an encrypted backup only into an empty local vault', async ({page}) => {
  await open(page,'empty')
  await button(page,'Recuperar backup').click()
  await page.locator('dialog [name=password]').fill('example-local-password')
  await page.locator('dialog [name=passphrase]').fill('example-recovery-phrase')
  await button(page,'Escolher backup').click()
  await expect(page.getByText('Cofre recuperado com 1 chave.')).toBeVisible()
  await expect(page.locator('.key-head code')).toHaveText('/local/service')
  await expect(button(page,'Recuperar backup')).toHaveCount(0)
  expect(await calls(page)).not.toContain('profiles')
})

test('grant consent includes the displayed snapshot, password, argv and limited lifetime', async ({page}) => {
  await open(page,'grants')
  await button(page,'Projetos').click()
  await button(page,'Autorizar').click()
  const dialog = page.getByRole('dialog')
  await expect(dialog.getByText('FIRST → /local/service')).toBeVisible()
  await expect(dialog.getByText(/janela bloqueada/)).toBeVisible()
  await page.getByPlaceholder('pnpm').fill('pnpm')
  await button(page,'Adicionar argumento').click()
  await page.getByLabel('Argumento 1').fill('dev')
  const ttl = dialog.getByRole('spinbutton')
  await expect(ttl).toHaveValue('60')
  const submit = dialog.getByRole('button',{name:'Autorizar',exact:true})
  await dialog.getByRole('checkbox').check()
  await ttl.fill('15')
  await expect(submit).toBeDisabled()
  await dialog.getByRole('checkbox').check()
  await page.locator('dialog [name=password]').fill('example-local-password')
  await layout(page)
  await submit.click()
  await expect(page.getByText('Comando autorizado por 15 min.')).toBeVisible()
  await expect(page.locator('.command small')).toContainText('Até')
  await expect(button(page,'Executar')).toBeEnabled()
})

test('comparison and explicit plaintext export require the current password', async ({page}) => {
  await open(page,'grants')
  await button(page,'Projetos').click()
  await button(page,'Comparar chaves').click()
  await page.locator('dialog [name=password]').fill('example-local-password')
  await button(page,'Comparar agora').click()
  await expect(page.getByText(/Nenhum valor repetido/)).toBeVisible()
  await page.getByRole('dialog').getByText('Fechar',{exact:true}).click()
  await button(page,'Exportar .env').click()
  await expect(page.getByText(/em texto simples/)).toBeVisible()
  expect(await calls(page)).not.toContain('chooseExport')
  await page.locator('dialog [name=password]').fill('example-local-password')
  await button(page,'Escolher destino').click()
  await expect(page.getByText(/exportada\(s\) em texto simples/)).toBeVisible()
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

async function reviewRequest(page:Page, name:string) {
  await open(page,'requests')
  await expect(page.locator('.request-count')).toHaveText('5')
  await button(page,'Pedidos da IA').click()
  await page.getByRole('article').filter({hasText:name}).getByRole('button',{name:'Revisar'}).click()
  const dialog = page.getByRole('dialog')
  await expect(dialog.getByText('/example',{exact:true})).toBeVisible()
  return dialog
}

async function approveRequest(page:Page) {
  const dialog = page.getByRole('dialog')
  await expect(button(page,'Aprovar pedido')).toBeDisabled()
  await dialog.getByLabel(/Conferi o projeto/).check()
  await dialog.locator('[name=password]').fill('example-local-password')
  await layout(page)
  await button(page,'Aprovar pedido').click()
  await expect(page.getByText(/Pedido aprovado/)).toBeVisible()
  await expect(page.locator('.request-count')).toHaveText('4')
  const invoked = await calls(page)
  expect(invoked.filter(call => call === 'list')).toHaveLength(2)
  expect(invoked.filter(call => call === 'projects')).toHaveLength(2)
  expect(invoked).not.toContain('reveal')
  expect(invoked).not.toContain('copy')
  expect(invoked).not.toContain('save')
  expect(invoked).not.toContain('bind')
  expect(invoked).not.toContain('import')
}

test('review an internal random secret request with a pinned destination and no value field', async ({page}) => {
  const dialog = await reviewRequest(page,'SESSION_KEY')
  await expect(dialog.getByText(/cadastrará este novo projeto no cofre local/)).toBeVisible()
  await expect(dialog.getByText('/local/project/dev/session_key')).toBeVisible()
  await expect(dialog.locator('input[type=password]')).toHaveCount(1)
  await expect(dialog.getByText(/revoga as autorizações/)).toBeVisible()
  expect(await calls(page)).not.toContain('approveRequest')
  await approveRequest(page)
})

test('save only from masked app input, clearing both inputs on rejection and rechecking consent', async ({page}) => {
  const dialog = await reviewRequest(page,'SERVICE_TOKEN')
  await expect(dialog.getByText(/cadastrará este novo projeto no cofre local/)).toHaveCount(0)
  const secret = dialog.locator('[name=secret]')
  const password = dialog.locator('[name=password]')
  await expect(secret).toHaveAttribute('type','password')
  await secret.fill('EXAMPLE_INPUT_FOR_TEST_ONLY')
  await dialog.getByRole('checkbox').check()
  await password.fill('wrong-password')
  await button(page,'Aprovar pedido').click()
  await expect(dialog.getByRole('alert')).toHaveText('Senha inválida.')
  await expect(secret).toHaveValue('')
  await expect(password).toHaveValue('')
  await expect(dialog.getByRole('checkbox')).not.toBeChecked()
  await secret.fill('EXAMPLE_INPUT_FOR_TEST_ONLY')
  await approveRequest(page)
  expect(await page.evaluate(() => JSON.stringify([localStorage,sessionStorage,document.body.innerText]))).not.toContain('EXAMPLE_INPUT_FOR_TEST_ONLY')
})

for (const name of ['SHARED_KEY','FIXED_KEY']) {
  test('bind a key by reviewed reference only ('+name+')', async ({page}) => {
    const dialog = await reviewRequest(page,name)
    if (name === 'SHARED_KEY') {
      await expect(dialog.getByRole('checkbox')).toBeDisabled()
      await dialog.getByRole('combobox').selectOption('/local/service')
    } else await expect(dialog.getByRole('combobox')).toHaveCount(0)
    await expect(dialog.locator('.request-link')).toContainText('/local/service')
    await approveRequest(page)
  })
}

test('choose the source in the app, then opt in to matching keys and aliases by name', async ({page}) => {
  const dialog = await reviewRequest(page,'Importar .env')
  await expect(button(page,'Ver prévia')).toBeDisabled()
  await button(page,'Escolher .env').click()
  await expect(dialog.getByText('/example/.env',{exact:true})).toBeVisible()
  await dialog.locator('[name=password]').fill('example-local-password')
  await button(page,'Ver prévia').click()
  await expect(dialog.getByText(/já existe no cofre/)).toBeVisible()
  await expect(dialog.getByText(/primeiras 60 chaves/)).toBeVisible()
  await expect(dialog.locator('[name=password]')).toHaveValue('')
  await expect(dialog.getByLabel(/Conferi o projeto/)).toBeDisabled()
  expect(await calls(page)).not.toContain('approveRequest')
  await dialog.getByRole('checkbox',{name:/^MATCH/}).check()
  await dialog.getByLabel('Destino de MATCH').selectOption('/local/service')
  await dialog.getByRole('checkbox',{name:/^NEW_KEY/}).check()
  await dialog.getByRole('checkbox',{name:/^NEW_ALIAS/}).check()
  await dialog.getByLabel(/Conferi o projeto/).check()
  await dialog.getByLabel('Destino de NEW_ALIAS').selectOption('/local/project/dev/new_key')
  await expect(dialog.getByLabel(/Conferi o projeto/)).not.toBeChecked()
  await approveRequest(page)
})

test('decline a request without credentials or a write to the vault', async ({page}) => {
  await open(page,'requests')
  await button(page,'Pedidos da IA').click()
  const row = page.getByRole('article').filter({hasText:'SESSION_KEY'})
  await row.getByRole('button',{name:'Recusar'}).click()
  await expect(page.locator('dialog input')).toHaveCount(0)
  await button(page,'Recusar pedido').click()
  await expect(page.getByText(/Pedido recusado/)).toBeVisible()
  await expect(row).toHaveCount(0)
  expect(await calls(page)).not.toContain('approveRequest')
  expect(await calls(page)).not.toContain('save')
})

test('a stale request loses both inputs on focus and polling never extends idle time', async ({page}) => {
  await page.clock.install()
  const dialog = await reviewRequest(page,'SERVICE_TOKEN')
  await dialog.locator('[name=secret]').fill('EXAMPLE_INPUT_FOR_TEST_ONLY')
  const before = await calls(page)
  await page.clock.fastForward(6000)
  const later = (await calls(page)).slice(before.length)
  expect(later).toContain('pendingRequests')
  expect(later).not.toContain('activity')
  await page.evaluate(() => {
    window.dispatchEvent(new Event('fixture:expire'))
    window.dispatchEvent(new Event('focus'))
  })
  await expect(dialog.locator('input')).toHaveCount(0)
  await expect(button(page,'Aprovar pedido')).toHaveCount(0)
  await button(page,'Voltar aos pedidos').click()
  await expect(page.getByText('Nenhum pedido pendente')).toBeVisible()
  expect(await calls(page)).not.toContain('approveRequest')
})

test('switching vaults and locking clears the badge and request list', async ({page}) => {
  await open(page,'requests')
  await expect(page.locator('.request-count')).toHaveText('5')
  await button(page,'Escolher cofre').click()
  await page.getByRole('dialog').getByText('personal',{exact:true}).click()
  await button(page,'Pedidos da IA').click()
  await expect(page.getByText('Nenhum pedido pendente')).toBeVisible()
  await expect(page.locator('.request-count')).toHaveCount(0)
  await button(page,'Bloquear cofre').click()
  await expect(page.getByText('Desbloqueie seu cofre')).toBeVisible()
  await expect(button(page,'Pedidos da IA')).toHaveCount(0)
})

test('a dismissed request discards secrets and cannot grant consent on reopen', async ({page}) => {
  const dialog = await reviewRequest(page,'SERVICE_TOKEN')
  await dialog.locator('[name=secret]').fill('EXAMPLE_INPUT_FOR_TEST_ONLY')
  await dialog.locator('[name=password]').fill('example-local-password')
  await dialog.getByRole('checkbox').check()
  await page.keyboard.press('Escape')
  await page.getByRole('article').filter({hasText:'SERVICE_TOKEN'}).getByRole('button',{name:'Revisar'}).click()
  await expect(dialog.locator('[name=secret]')).toHaveValue('')
  await expect(dialog.locator('[name=password]')).toHaveValue('')
  await expect(button(page,'Aprovar pedido')).toBeDisabled()
  expect(await calls(page)).not.toContain('approveRequest')
  await page.evaluate(() => window.dispatchEvent(new Event('vaultcenter:locked')))
  await expect(page.getByText('Desbloqueie seu cofre')).toBeVisible()
  await expect(dialog).toHaveCount(0)
})
