import { t } from './i18n'
import type { FormEvent } from 'react'
import { useTask, rpc, type Scope } from './api'
import { Actions, Field, Modal, Notice, PasswordField } from './ui'

export function LocalBackup({ scope, recover, close }: {
  scope: Scope; recover: boolean; close: () => void
}) {
  const { busy, error, run } = useTask()
  const { ws, keys, loaded } = scope
  const unavailable = !ws.local || !loaded || (recover ? keys.length !== 0 : keys.length === 0)
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = event.currentTarget
    void run(async () => {
      if (unavailable) throw new Error(t('Confira o conteúdo do cofre antes de continuar.'))
      const fields = new FormData(form)
      const password = String(fields.get('password'))
      const passphrase = String(fields.get('passphrase'))
      if (Array.from(passphrase.trim()).length < 16 || new TextEncoder().encode(passphrase).length > 1024) {
        throw new Error(t('Use uma frase de pelo menos 16 caracteres e até 1.024 bytes.'))
      }
      if (!recover && password.trim() === passphrase.trim()) throw new Error(t('Escolha uma frase diferente da senha local.'))
      if (!recover && passphrase !== fields.get('confirm')) throw new Error(t('As frases de recuperação não coincidem.'))
      form.reset()
      const { count } = await rpc<{ count: number }>(recover ? 'recoverLocal' : 'backupLocal', {
        workspace: ws.workspace, password, passphrase
      })
      close()
      const message = recover ? (count === 1 ? t('Cofre recuperado com 1 chave.') : t('Cofre recuperado com {count} chaves.', {count})) : (count === 1 ? t('Backup criptografado criado com 1 chave.') : t('Backup criptografado criado com {count} chaves.', {count}))
      await scope.refresh(message)
    })
  }
  return <Modal title={recover ? t('Recuperar backup') : t('Criar backup criptografado')} close={close} busy={busy}>
    <form className="stack" autoComplete="off" onSubmit={submit}>
      <p>{recover ? t('Escolha um backup do VaultCenter para restaurar as chaves e suas versões neste cofre local vazio.') :
        t('O arquivo inclui todas as versões das chaves locais. Guarde uma cópia em outro dispositivo.')} {t('Projetos, vínculos, permissões e chaves da AWS ficam de fora.')}</p>
      <PasswordField busy={busy}/>
      <Field label={t('Frase de recuperação')} hint={recover ? t('Use a frase escolhida quando o backup foi criado.') : t('Use 16 caracteres ou mais e escolha uma frase diferente da senha local.')}>
        <input name="passphrase" type="password" required minLength={16} disabled={busy} autoComplete="off"/>
      </Field>
      {!recover && <>
        <Field label={t('Confirme a frase')}><input name="confirm" type="password" required minLength={16} disabled={busy} autoComplete="off"/></Field>
        <Notice kind="warning">{t('Guarde a frase separada do arquivo. Se você a perder, não será possível recuperar o backup.')}</Notice>
      </>}
      {error && <Notice kind="error">{error}</Notice>}
      <Actions busy={busy} disabled={unavailable} close={close} label={recover ? t('Escolher backup') : t('Escolher destino')}/>
    </form>
  </Modal>
}
