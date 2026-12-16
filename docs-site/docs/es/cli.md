---
title: Terminal
---

# VaultCenter en la terminal

El binario `vaultcenter` usa el mismo catálogo, la misma contraseña y los mismos vínculos que la aplicación de escritorio. Sin `-w`, el destino es la bóveda local. En las operaciones protegidas, la contraseña se lee desde la terminal sin eco. El primer uso protegido permite configurar la contraseña. Los metadatos y la ejecución de tareas con autorización vigente siguen disponibles con la ventana bloqueada.

El paquete completo incluye dos programas opcionales. Usa [`vaultcenter-rotate`](rotation.md) para procesar políticas ya aprobadas y gestionar una cuenta de servicio de OpenAI. Usa [`vaultcenter-session`](temporary-sessions.md) para autorizar una tarea con credenciales temporales de AWS. En los paquetes RPM y DEB, estos programas están en `/usr/lib/vaultcenter/bin`.

## Bóveda local {#cofre-local}

Ejecútalo en la carpeta del proyecto. La copia incluye todas las versiones de las claves locales. Elige un archivo nuevo fuera del proyecto.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

En una instalación con la bóveda vacía, usa `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Consulta la [guía de recuperación](local-vault.md) antes de cambiar de equipo.

## Prueba sin cuenta de AWS {#teste-sem-conta-aws}

En la raíz del repositorio, instala la CLI con Rust estable.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

El perfil `demo` guarda solo versiones y datos ficticios. El comando `simular` actualiza la versión consumida sin iniciar un proceso. La demostración ignora la entrada de `save` y rechaza la lectura y la exportación de archivos de secretos.

Todos los comandos aceptan `--help`. Usa `--json` para obtener una línea de JSON por resultado. El entorno predeterminado es `dev`. Selecciona las cuentas de AWS y la demostración de forma explícita con `-w`, y el proyecto con `-p`. El directorio actual nunca determina una cuenta por sí solo.

## Conectar una cuenta {#conectar-uma-conta}

Los ejemplos siguientes usan nombres ficticios. Configura un perfil en la AWS CLI v2 con los permisos mínimos para tu prefijo. Usa `--sso` con IAM Identity Center. Quita esa opción si el perfil usa `aws login`. Define `ACCOUNT_ID` con los 12 dígitos de la cuenta esperada y compáralos con el resultado de `identify` antes de conectar.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter valida la identidad en STS y restringe las referencias al prefijo elegido. El perfil de AWS y la política de IAM también deben respetar esa separación. Usa espacios distintos para cuentas personales, empresas y entornos que exijan niveles de acceso diferentes.

## Crear y compartir una clave {#criar-e-compartilhar-uma-chave}

El comando `save` pide el valor sin eco. No pongas el secreto en los argumentos. Con `--stdin`, proporciona el valor directamente por un canal privado de otro proceso. El lector elimina un salto de línea final y acepta hasta 4096 bytes. Una creación normal falla si la ruta ya existe.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Dentro de la carpeta de cada proyecto, usa `init` una vez por entorno. A continuación, el primer bloque se aplica a la carpeta del editor y el segundo a la del indexador.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Las aplicaciones pueden usar nombres distintos para un mismo parámetro. `bind` combina referencias. Para cambiar la ruta de un vínculo existente, revisa el origen y usa `bind --replace NOME=/caminho`. Para eliminar solo el vínculo local, usa `unbind NOME`. Un cambio de carpeta o de vínculos invalida las autorizaciones de ejecución de ese entorno.

Para investigar duplicados ya guardados en rutas distintas, usa `vaultcenter -w equipe compare --confirm`. La confirmación autoriza la lectura descifrada de hasta 60 parámetros vinculados en esa cuenta. La comparación se hace en memoria y devuelve solo los grupos de rutas iguales. Ninguna referencia se cambia automáticamente.

## Importar y exportar {#importar-e-exportar}

En la raíz del proyecto, usa `scan` para listar nombres de archivos locales e `import` sin `--apply` para leer la vista previa. Revisa los nombres, los indicios de datos sensibles y los duplicados. La clasificación por nombre es una ayuda para la revisión.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- El lector acepta archivos regulares UTF-8 de hasta 1 MiB, con hasta 512 variables, en los formatos `.env`, `.env.sufixo` y `nome.env`. La importación exige un archivo dentro del proyecto. No hay ejecución de shell ni expansión de variables.
- Repite `--map` para seleccionar varias variables. Con `--apply`, la CLI vuelve a leer el archivo, comprueba la coherencia de esa lectura durante la escritura y usa los valores presentes en esa ejecución. Una vista previa anterior no reserva la versión del archivo.
- Un valor igual en el destino puede reutilizarse. Un valor distinto impide la importación. Un fallo de red en medio de varias creaciones puede dejar parte de los parámetros en SSM. Comprueba `list` y `audit` antes de repetir. El archivo original queda intacto.
- Exporta solo si el programa exige datos en disco. `vaultcenter -w equipe -p editor export .env.local --confirm` crea un archivo nuevo de texto sin cifrar en la carpeta del proyecto, con modo `0600` en Unix. Los archivos existentes no se sustituyen. Comprueba los permisos del directorio y las reglas de exclusión de Git.

## Autorizar y ejecutar {#autorizar-e-executar}

Revisa el ejecutable, el directorio, los scripts y las dependencias. Usa una ruta absoluta siempre que puedas. Aprobar un gestor de paquetes también da acceso al código que este inicie. Los argumentos forman parte del registro local y nunca deben contener secretos.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

La aprobación pide la contraseña y una confirmación en la terminal. Vale 60 minutos por defecto, de 1 a 1440 minutos. La llamada tiene que repetir el comando y los argumentos exactos después de `--`. El núcleo comprueba la revisión, la carpeta, los vínculos y el SHA-256 del ejecutable. Los scripts que carga un intérprete y las dependencias siguen bajo tu responsabilidad.

Cuando los tres flujos están conectados a una terminal interactiva, el programa recibe esa terminal. Si algún flujo está redirigido, se aplica el modo restringido de los [agentes](agents.md), sin entrada ni salida y con un límite de cinco minutos. El comando `run` devuelve el código de salida del programa cuando está entre 0 y 255.

## Cambiar la clave y encontrar a los consumidores {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Usa los números reales del historial. Una restauración crea otra versión en SSM. El servicio no ofrece un cambio condicional atómico entre la comprobación y la escritura. Ante una discrepancia o un fallo, consulta el historial antes de repetir. Actualizar el parámetro no crea ni revoca la credencial en el proveedor externo.

El diagnóstico compara los parámetros disponibles con la última ejecución registrada por VaultCenter. Una clave nueva solo llega al programa en el siguiente arranque. `doctor` termina con 0 cuando todo está al día, con 2 si faltan nombres o hay versiones antiguas y con 1 si la consulta falla.

## Transportar solo referencias {#transportar-apenas-referencias}

Para crear un `vault.toml` nuevo en la carpeta actual, ejecuta `vaultcenter -w equipe -p editor manifest write`. El manifiesto incluye los entornos registrados del proyecto. Para un proyecto con un único entorno, el archivo puede quedar así.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Revisa la sensibilidad de los nombres y las rutas antes de compartir el archivo. No incluye valores, rutas locales de ejecución ni autorizaciones. En otra máquina, registra el espacio, entra en la carpeta del proyecto y haz la comprobación.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

La segunda línea sustituye los vínculos locales **de ese entorno** por los que haya en el archivo en ese momento. Ningún comando lee el manifiesto automáticamente. Vuelve a revisar la tarea antes de autorizar la ejecución.

## Referencia de comandos {#referencia-de-comandos}

Opciones que valen para todos los comandos:

| Opción | Efecto |
| --- | --- |
| `-w`, `--workspace` | Elige la bóveda. Sin ella, vale la bóveda local. Para AWS y la demostración, la elección es siempre explícita. |
| `-p`, `--project` | Proyecto registrado en VaultCenter. |
| `-e`, `--env` | Entorno del proyecto. El valor predeterminado es `dev`. |
| `--json` | Una línea de JSON por resultado, para scripts. |

| Comando | Qué hace |
| --- | --- |
| `demo` | Prepara la demostración aislada, sin acceder a AWS. |
| `profiles` | Lista los perfiles locales de la AWS CLI. |
| `login --profile P --region R [--sso]` | Abre la autenticación del perfil en el navegador. |
| `identify --profile P --region R` | Comprueba mediante STS la cuenta del perfil. |
| `workspaces` | Lista las bóvedas registradas. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Une la bóveda de `-w` a una cuenta, región y prefijo, tras validar la sesión. |
| `list` | Lista solo los metadatos de las claves. |
| `compare --confirm` | Compara en memoria hasta 60 claves vinculadas y muestra solo las rutas duplicadas. |
| `save CAMINHO [--expected-version N] [--stdin]` | Crea una clave o guarda una versión nueva. Lee el valor sin eco. |
| `history CAMINHO` | Lista las versiones, sin los valores. |
| `restore CAMINHO --version N --expected-version M --confirm` | Copia una versión antigua como versión nueva. |
| `projects` | Lista los proyectos y los vínculos. |
| `init` | Registra la carpeta actual para `-w`, `-p` y `-e`. |
| `bind NOME=/caminho... [--replace]` | Añade vínculos. Los cambios revocan las autorizaciones del entorno. |
| `unbind NOME...` | Elimina el vínculo local sin borrar la clave. |
| `manifest write` / `manifest apply [--confirm]` | Escribe o aplica el `vault.toml` de la carpeta actual. |
| `scan` | Lista los archivos `.env` de la carpeta actual, sin abrirlos. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Muestra la vista previa de la importación. Solo escribe con `--map` y `--apply`. |
| `doctor` | Señala nombres ausentes y versiones antiguas. Termina con 2 si hay pendientes. |
| `export ARQUIVO --confirm` | Escribe los valores en texto sin cifrar en un archivo nuevo, con permisos restringidos. |
| `backup ARQUIVO` | Crea una copia cifrada de todas las versiones de la bóveda local. |
| `recover ARQUIVO` | Restaura una copia en una bóveda local vacía. |
| `approve [--ttl-minutes N] -- COMANDO...` | Autoriza un comando exacto, de 1 a 1440 minutos (60 por defecto). |
| `revoke -- COMANDO...` | Revoca la autorización de un comando exacto. |
| `run -- COMANDO...` | Ejecuta una tarea autorizada. |
| `audit` | Muestra los eventos locales, sin valores. |
| `request NOME` | Registra una solicitud en la actividad local, sin conceder acceso. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Inicia el servidor MCP por stdio. Consulta [Agentes y MCP](agents.md). |

Todos los comandos aceptan `--help` con la descripción completa de las opciones.
