---
title: Copia de seguridad en S3
---

# Copias de seguridad portátiles en S3 desde Linux

El servicio sigue la bóveda local mientras el usuario está conectado. Después de una escritura en SQLite, espera dos segundos, compara el estado con el último envío confirmado y crea una copia cuando hay cambios. La comprobación también se ejecuta tras el inicio de sesión y aproximadamente cada cinco minutos. Los cambios rápidos pueden generar una única copia con varias versiones de las claves.

El archivo sigue en el formato `VCBACK01`. Usa la misma frase de recuperación de la copia que elegiste al activar la serie. Para restaurar, descarga la versión que quieras y abre **Restaurar copia de seguridad** en una bóveda vacía. La copia contiene referencias, valores e historial de versiones. Los manifiestos de proyecto y los permisos de ejecución quedan aparte. El servicio no copia a AWS la base de datos SQLite, los datos de autenticación ni las entradas del llavero.

## Primera instalación {#primeira-instalacao}

Esta configuración es opcional. El instalador no crea cuentas, buckets ni usuarios de IAM. Usa la bóveda local predeterminada en una sesión gráfica de Linux con systemd de usuario y Secret Service desbloqueado. Si el equipo ya tiene el servicio, comprueba su estado en la sección [Operación](#operacao-no-computador-configurado). No repitas la instalación sobre la configuración existente.

1. En VaultCenter, crea una copia portátil actual y comprueba la recuperación en una bóveda vacía. Guarda la frase por separado. Hasta que termines la configuración, evita editar las claves.
2. En la cuenta de AWS de destino, prepara un bucket de S3 privado de uso general, con las ACL desactivadas, todos los bloqueos de acceso público, SSE-S3 y [versionado activo](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Espera 15 minutos después de activar el versionado por primera vez. Usa un nombre sin puntos. El objeto `portable/VaultCenter.vcbackup` debe estar libre. Usa un bucket distinto para cada bóveda.
3. Crea un usuario de IAM exclusivo para el envío, sin ruta personalizada, inicio de sesión en la consola, grupos ni otros permisos. Sustituye `meu-bucket-de-backup` en la política siguiente por el nombre elegido y asigna la política al usuario. Crea una clave de acceso exclusiva y prepárate para escribirla en la terminal. No uses una credencial administrativa.

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. Comprueba que tienes Python 3.11 o superior, `/usr/bin/secret-tool`, `/usr/bin/systemctl` y la AWS CLI v2 en `~/.local/bin/aws`. Si ya usas la AWS CLI v2 en otra ruta, crea un enlace a ese ejecutable en el lugar esperado. Usa la misma cuenta de Linux que posee la bóveda, sin `sudo`.
5. Con el RPM o el DEB instalado, entra en `/usr/lib/vaultcenter`. Con el paquete completo `.tar.gz`, entra en la carpeta extraída que contiene `bin/` y `scripts/`. Ejecuta el comando siguiente en Bash. Los cuatro primeros campos identifican el destino. Ninguno de ellos es el ID de la clave de acceso.

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

Comprueba el destino, escribe `ATIVAR` e introduce la contraseña local y la frase de la copia en los campos ocultos. A continuación, escribe el ID y la clave secreta de acceso de IAM en los dos campos ocultos del instalador. No pongas nunca esos valores en la línea de comandos. El primer envío usa la propia copia comprobada. El monitor solo se activa después de que S3 confirme la escritura.

Si el instalador indica que se puede reanudar, repite el comando con los mismos parámetros y `--resume` en la misma distribución. Si el objeto ya existe sin un recibo local, comprueba la versión y el archivo en AWS antes de cualquier nuevo intento. El primer envío nunca sustituye un objeto existente.

## Autorización y límites {#autorizacao-e-limites}

- La autorización es local e independiente de MCP. El comando `vaultcenter-backup enable` pide confirmación en la terminal, la contraseña local y la frase de una copia ya probada. Autentica el archivo y compara su contenido con la bóveda antes de autorizar.
- La serie usa un salt Argon2id nuevo. VaultCenter guarda solo el salt y la clave derivada de la serie, cifrados con la clave del sistema y ligados a la identidad de la bóveda y al destino de S3. Cada archivo usa un nonce aleatorio de 192 bits y XChaCha20-Poly1305. La contraseña y la frase de recuperación quedan fuera de la configuración.
- La clave derivada permite abrir las copias automáticas de esa serie. Protege la sesión local y el llavero. El proceso que genera los archivos necesita acceder a los valores en memoria. La integración con S3 recibe el archivo cifrado.
- La autorización dura hasta que se revoca. Hacer una nueva copia de seguridad manual o cambiar la contraseña local no cambia la frase de la serie automática. Para sustituir la frase, revoca el acceso y autoriza una serie nueva con una copia reciente de la misma bóveda. Las versiones antiguas siguen exigiendo la frase que las originó.
- El remitente usa una credencial dedicada en el Secret Service y un descriptor anónimo sellado para la AWS CLI. No usa el perfil administrativo de la máquina. La autorización de IAM necesaria es `s3:PutObject` sobre el objeto `portable/VaultCenter.vcbackup`, con HTTPS y SSE-S3 AES256. No concedas lectura, listado ni eliminación al remitente. La recuperación exige un inicio de sesión independiente con permiso de lectura.
- Usa un bucket privado, con las ACL desactivadas, versionado activo y bloqueo de acceso público. El sistema verifica la cuenta y el usuario mediante STS, el propietario esperado del bucket, la respuesta del checksum SHA-256 y el identificador de versión. El archivo y el recibo locales se actualizan solo después de la confirmación de S3. Una respuesta perdida puede provocar una versión nueva al reenviar.
- El versionado conserva las generaciones anteriores. Una persona con poder administrativo aún puede eliminarlas. El servicio no usa Object Lock y no define caducidad ni eliminación automática.

## Operación en el equipo configurado {#operacao-no-computador-configurado}

El comando auxiliar `vaultcenter-backup` se compila por separado en Linux. La instalación del servicio es opcional y local. La aplicación predeterminada no activa ninguna cuenta de AWS ni crea recursos en la nube.

| Componente | Ubicación |
| --- | --- |
| Comando de autorización | `~/.local/bin/vaultcenter-backup` |
| Generador y remitente | `~/.local/libexec/vaultcenter-backup` y `~/.local/libexec/vaultcenter-s3.py` |
| Configuración privada | `~/.config/vaultcenter-s3/config.json` |
| Última copia confirmada | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Recibo de S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Unidades del usuario | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

El recibo registra la fecha UTC, los recuentos, el identificador de versión de S3, el destino y el digest del archivo cifrado. El marcador `~/.local/state/vaultcenter-s3/pending` indica que falló el último intento. Con la sesión abierta, el servicio muestra una notificación de fallo como máximo una vez por hora. Una copia sin cambios no genera tráfico hacia AWS.

Para comprobar el monitor y los intentos recientes, usa

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Para pausar los envíos, usa

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Para reanudar mientras la autorización siga vigente, usa

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Para cancelar la serie, pausa los envíos y ejecuta `vaultcenter-backup revoke` en la terminal local. El comando elimina la autorización cifrada. Las copias anteriores permanecen. Si retiras la máquina definitivamente, desactiva también la credencial dedicada en IAM y elimina la entrada del Secret Service. Revocar el acceso local no invalida las credenciales de red.

## Prueba aislada {#teste-isolado}

La prueba usa una carpeta temporal en memoria, otro llavero y una simulación de la API de S3 sin conexión de red. Requiere Linux, Bubblewrap, Secret Service de GNOME, D-Bus, Python 3 y pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
