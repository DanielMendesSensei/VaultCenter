# Conceptos

VaultCenter separa tres cosas que suelen mezclarse en un `.env`: el valor secreto, el nombre que espera cada programa y el permiso para usar el valor. Esta página explica los términos que aparecen en la app, en la CLI y en MCP.

## Bóveda {#cofre}

Una bóveda (en la CLI, un espacio, que se elige con `-w`) es el lugar donde se guardan las claves. Hay tres tipos:

| Bóveda | Dónde se guardan los valores | Cuándo usarla |
| --- | --- | --- |
| **Bóveda local** | En el archivo `local.sqlite3` de este equipo, cifrados con una clave guardada en el llavero del sistema | Es la opción predeterminada. Funciona sin conexión. Las rutas empiezan por `/local/`. |
| **Cuenta de AWS** | En AWS Systems Manager Parameter Store, como `SecureString` | Para compartir claves con un equipo. Cada bóveda de AWS queda ligada a un perfil, una cuenta, una región y un prefijo. |
| **Demostración** | En ninguna parte: los valores son sintéticos | Para conocer la app sin credenciales. |

En la CLI, omitir `-w` elige siempre la bóveda local. La carpeta actual nunca elige por sí sola una cuenta de AWS.

## Clave y versión {#chave-e-versao}

Una clave es un valor secreto guardado en una ruta, como `/local/shared/model` o `/equipe/dev/shared/model`. Cada vez que se guarda se crea una versión nueva (`v1`, `v2`...). El historial conserva las versiones anteriores, y una restauración copia una versión antigua como versión nueva, sin borrar nada.

Cambiar el valor en VaultCenter no emite ni revoca la credencial en el servicio de origen. Eso depende del proveedor; consulta [Proveedores](providers.md).

## Proyecto, entorno y vínculo {#projeto-ambiente-e-vinculo}

- **Proyecto** es una carpeta registrada con un nombre, como `editor`.
- **Entorno** separa las configuraciones de un mismo proyecto, como `dev` y `prod`. El valor predeterminado es `dev`.
- **Vínculo** asocia el nombre de una variable con la ruta de una clave, por ejemplo `MODEL_KEY=/local/shared/model`.

Varios proyectos pueden apuntar a la misma clave con nombres distintos. Cuando la clave cambia, todos reciben la versión nueva en la siguiente ejecución, y el diagnóstico muestra quién ha ejecutado todavía con la anterior.

## Autorización {#autorizacao}

Una autorización permite que un comando exacto (ejecutable, argumentos y carpeta) reciba los valores de un proyecto y un entorno. Tiene un plazo y caduca cuando cambian la carpeta, los vínculos o el ejecutable. El núcleo comprueba el SHA-256 del ejecutable antes de cada ejecución.

Existen tres vías de autorización, independientes entre sí:

| Vía | Quién la usa | Dónde se aprueba |
| --- | --- | --- |
| Tareas de la CLI | `vaultcenter run` | Contraseña y confirmación en la terminal, de 1 a 1440 minutos |
| Tarea fija de MCP | Un agente de IA, con `vaultcenter_run` | Aprobación de la misma tarea desde la CLI |
| Programas locales | `vaultcenter-app` en Linux | Revisión en la terminal, 24 horas por defecto |

## Solicitudes de la IA {#pedidos-da-ia}

Un agente conectado mediante MCP puede pedir que se genere, guarde, importe o vincule una clave. La solicitud entra en la cola **Solicitudes de la IA** de la app y caduca a los 15 minutos. Tú apruebas con la contraseña local y la confirmación del sistema. El agente recibe solo el resultado: nombres y rutas aprobados, nunca valores. Consulta [Agentes y MCP](agents.md).

## Copia de seguridad portátil y manifiesto {#backup-portatil-e-manifesto}

- La **copia de seguridad portátil** (`.vcbackup`) incluye todas las versiones de las claves locales y está protegida por una frase de recuperación. No incluye proyectos, vínculos ni autorizaciones.
- El **manifiesto** (`vault.toml`) incluye solo las referencias de un proyecto: nombres de variables y rutas, sin valores. Sirve para recrear los vínculos en otra máquina.

## Dónde se guardan los datos {#onde-ficam-os-dados}

- **Bóveda local:** cada versión se guarda en `local.sqlite3`, con el valor cifrado con XChaCha20-Poly1305. La clave aleatoria de 256 bits vive en el llavero del sistema.
- **AWS:** los parámetros se guardan en Parameter Store como `SecureString`. VaultCenter comprueba la cuenta mediante STS antes de acceder a SSM. Los parámetros nuevos usan el nivel Standard y la clave KMS configurada para escritura, o la predeterminada de SSM.
- **En este equipo:** SQLite guarda perfiles por nombre, cuenta, región, rutas, vínculos, versiones observadas, autorizaciones y eventos. El historial conserva hasta 200 eventos por bóveda. En Linux, la carpeta predeterminada es `~/.local/share/vaultcenter`.
- **La contraseña local** protege la ventana y las operaciones privilegiadas en la terminal. Las autorizaciones vigentes siguen funcionando con la ventana bloqueada.

Un programa autorizado puede leer y transmitir las variables que recibe. La exportación explícita crea un archivo de texto sin cifrar. Los límites completos están en el [modelo de seguridad](security.md).
