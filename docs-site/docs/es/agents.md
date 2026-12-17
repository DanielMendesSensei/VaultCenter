---
title: Agentes y MCP
---

# VaultCenter para agentes mediante MCP

El servidor habla [MCP por stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). En la configuración del cliente fijas el espacio, el proyecto, el entorno y, si hace falta, una única tarea. La IA puede pedir cambios en los vínculos. La aprobación ocurre en la aplicación. No envíes nunca una credencial por el chat.

La [rotación](rotation.md) y las [sesiones STS](temporary-sessions.md) exigen una aprobación local fuera de MCP. El agente no puede configurar programaciones, emitir una sesión de AWS ni recibir la clave administrativa. Una tarea autorizada de antemano usa la versión vigente en la siguiente ejecución. Revisa el programa y sus dependencias antes de permitir ese acceso.

## Usar varios proyectos locales con una sola configuración {#usar-varios-projetos-locais-com-uma-configuracao}

Si el cliente inicia el proceso MCP en la carpeta del proyecto, registra un servidor con `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Este modo usa solo la bóveda local, en el entorno `dev`, sin ejecución de comandos. El servidor rechaza `-w`, `-p`, otro entorno y tareas después de `--`.

Guarda el mapa en una carpeta privada fuera de los repositorios. En Unix, el archivo debe pertenecer a tu usuario, tener permiso `0600` y ser un archivo regular sin enlaces. Usa rutas absolutas canónicas, como las de `pwd -P`, y un identificador exclusivo por carpeta. Incluye solo las raíces que quieras autorizar. El límite del archivo es de 1 MiB.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

En los clientes con la sección `mcpServers`, la configuración queda así.

```json
{
  "mcpServers": {
    "vaultcenter": {
      "command": "/opt/tools/vaultcenter",
      "args": ["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json"]
    }
  }
}
```

El proceso elige la raíz más específica al iniciar. En el ejemplo, `editor/api/src` usa `editor-api`, `editor/docs` usa `editor` y `editor-old` queda fuera del mapa. Si no hay coincidencia, MCP se conecta con la lista de herramientas vacía, sin abrir el catálogo. Ningún archivo dentro del repositorio elige el ámbito. El agente no puede cambiarlo mediante argumentos. Un registro con la misma identidad en otra carpeta interrumpe la conexión.

De forma predeterminada, cada entrada incluye sus subcarpetas. Usa `"exact": true` en las carpetas que agrupan proyectos independientes. En el ejemplo, `site` está autorizado y `site/cliente` se queda sin herramientas, aunque haya una raíz más amplia en el mapa. Una entrada explícita más profunda sigue valiendo. Si se elimina una carpeta, las demás rutas siguen disponibles. Elimina la entrada antigua para evitar que la ruta vuelva a usarse.

Antes del primer registro están disponibles los cuatro tipos de solicitud de la cola, la consulta del recibo y la revisión local. Comprueba en la app la creación del proyecto, la carpeta y el primer vínculo. Al aprobar, la app guarda el proyecto y los vínculos juntos. Si rechazas la solicitud o la dejas caducar, la carpeta sigue sin registrar. Tras la aprobación, la sesión original aún puede consultar el recibo. Vuelve a conectar para trabajar con los vínculos nuevos.

El ámbito sigue a la carpeta del proceso en el momento del arranque. Al cambiar de proyecto o editar el mapa, cierra el proceso y vuelve a conectar. Si el cliente siempre arranca en una carpeta fija o reutiliza el mismo proceso entre proyectos, usa el selector local o configura un servidor explícito por proyecto.

### Elegir el proyecto en cada solicitud en Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

En un cliente sin una carpeta de trabajo de confianza, como Claude Desktop, usa los siguientes argumentos en lugar de los anteriores.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

El selector ignora la carpeta actual. Para cada solicitud de generación, registro de clave, importación o vínculo, VaultCenter abre una lista local de proyectos mediante `/usr/bin/zenity`. Comprueba el proyecto y la carpeta. Elegir el destino solo pone la solicitud en la cola. La aprobación sigue en la aplicación. Cancelar, dejar la ventana abierta durante 45 segundos o intentarlo sin interfaz gráfica interrumpe la solicitud.

El cliente recibe el identificador, el estado y el plazo. La tarjeta también muestra el recuento tras la aprobación. El mapa y los vínculos no aparecen en la respuesta. La consulta acepta solo los 50 identificadores más recientes emitidos por la misma conexión. Volver a conectar cierra esa consulta. En este modo no hay diagnóstico general, solicitud de acceso suelta ni ejecución de tareas.

## MCP App y revisión por lotes {#widget-e-revisao-em-lote}

Desde la versión 0.5.0, VaultCenter incluye una [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) en el servidor local: una tarjeta de revisión que aparece dentro de la conversación. En las versiones anteriores se llamaba widget. El recurso `ui://vaultcenter/review.html` usa el protocolo MCP Apps y acepta el puente de widgets de OpenAI, de modo que la misma tarjeta sirve para Claude y para Codex. Funciona sin servidor HTTP, túnel ni cuenta en la nube. La visualización depende del cliente y de la versión: en una terminal, la solicitud aparece como texto. La configuración local por `stdio` tiene que estar en el equipo que tiene la bóveda. No conecta un chat remoto con el equipo.

La tarjeta usa los colores, la fuente y los iconos de la aplicación y sigue el tema claro u oscuro del cliente. Muestra el estado de la solicitud, el plazo y el recuento aprobado, nunca nombres de variables, rutas ni valores.

![Tarjeta de la MCP App con una solicitud ficticia pendiente y el botón Revisar en este equipo](../assets/images/review-widget.png)

1. Solicita una importación por proyecto o el vínculo de una referencia existente. La solicitud caduca a los 15 minutos. Indica a la IA que use VaultCenter y pídele que no abra el archivo ni muestre su contenido.
2. En la tarjeta, haz clic en **Revisar en este equipo**. Si el cliente solo muestra texto, pide que llame a `vaultcenter_review` con el identificador de la solicitud o abre **Bóveda local → Solicitudes de la IA → Revisar lote**. Desbloquea la bóveda en la ventana nativa. Comprueba el proyecto destacado y las demás solicitudes incluidas.
3. La revisión reúne hasta 20 proyectos locales distintos en `dev`. Para cada importación, la aplicación prueba el `.env` de la raíz y, si no existe, un único archivo que termine en `.env`. Si hay dudas, elige el archivo en la aplicación. Usa **Seleccionar sugerencias** y comprueba los nombres. Un vínculo con una referencia explícita exige que marques la casilla del proyecto o de la variable. Para elegir una referencia distinta o buscar claves iguales en la bóveda, usa la revisión individual.
4. Haz clic en **Revisar**, comprueba los proyectos que quedarán fuera, los archivos y los destinos. Marca la confirmación, escribe la contraseña local y selecciona **Aprobar lote**. Comprueba el diálogo del sistema. La operación se detiene en el primer fallo de escritura y conserva lo que ya se ha aprobado. Las solicitudes que no estén en la selección siguen en la cola hasta que se atiendan o caduquen.
5. Actualiza la tarjeta para consultar esa solicitud. La herramienta `vaultcenter_review_status` devuelve solo el identificador, el estado, el plazo y el recuento aprobado. La consulta general `vaultcenter_request_status` de un proyecto fijo también puede devolver nombres y referencias aprobados. Ninguna de estas herramientas proporciona valores ni autoriza comandos.

![Revisión en la aplicación con uno de tres proyectos ficticios seleccionado](../assets/images/review-batch.png)

### Instalar en los clientes locales {#instalar-nos-clientes-locais}

- **Codex y Claude Code** pueden usar el mapa por carpeta descrito arriba. Reinicia el proceso MCP después de actualizar los binarios. Para la apertura automática, instala `vaultcenter` y `vaultcenter-desktop` de la misma versión en la misma carpeta de confianza.
- **Claude Desktop** muestra la tarjeta con la configuración `mcpServers` y el selector de Linux indicado arriba. En Linux, el archivo es `~/.config/Claude/claude_desktop_config.json`. Puede contener secretos de otros servidores, así que edítalo tú mismo y no pegues su contenido en una conversación. Si el cliente reinicia la conexión, sigue las solicitudes anteriores directamente en VaultCenter.
- **ChatGPT Desktop y Codex** con compatibilidad con [plugins locales](https://developers.openai.com/plugins/deploy/desktop-only) usan el paquete `vaultcenter-widget` de la página de versiones, que incluye la MCP App como plugin. Pide el proyecto mediante Zenity en cada solicitud. Crea primero el mapa en `~/.config/vaultcenter/projects.json` con permiso `0600` y comprueba el paquete con `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.2-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.2"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Vuelve a abrir el cliente y comprueba que el plugin esté habilitado. Si ya hay un servidor por carpeta, elige solo uno de ellos para enviar cada solicitud. El paquete contiene los binarios y las configuraciones públicas del plugin. Mantén el mapa privado fuera de él. Instala el paquete nuevo con cada versión. Para generar el paquete a partir del código, compila los dos ejecutables según la [guía de compilación](install.md#compilar) y ejecuta `bash scripts/package-widget.sh` con una carpeta nueva, fuera del repositorio.

## Conectar un proyecto local {#conectar-um-projeto-local}

Registra el proyecto y el entorno en la aplicación o ejecuta `vaultcenter -p editor -e dev init` en la carpeta del proyecto. Configura el cliente MCP con la ruta absoluta del binario instalado. El ejemplo usa la bóveda local predeterminada, sin acceso a ninguna tarea.

```json
{
  "mcpServers": {
    "vaultcenter-editor": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-p", "editor", "-e", "dev", "mcp"]
    }
  }
}
```

Usa el mismo usuario y el mismo directorio de datos que la aplicación. Para un espacio de AWS ya registrado, incluye `"-w", "equipe"` antes de `"-p"`. Crea una configuración por proyecto y entorno.

## Aprobar una solicitud {#aprovar-um-pedido}

Por ejemplo, pide a la IA que genere `JWT_SECRET` mediante VaultCenter y que espere tu aprobación. Para una credencial emitida por otro servicio, pide que solicite el registro de la variable por su nombre.

1. La IA recibe un identificador, el estado de la solicitud y un plazo en segundos Unix. La solicitud puede llegar con la aplicación cerrada.
2. Abre el espacio correspondiente en la aplicación, entra en **Solicitudes de la IA** y comprueba la acción, el proyecto, la carpeta, el entorno y los vínculos. Para rechazarla, usa **Rechazar**.
3. Para guardar una credencial externa, escribe el valor en el campo protegido de la app. Para importar, elige un archivo dentro del proyecto y selecciona las variables en la vista previa. Para vincular, elige una clave existente o comprueba la referencia sugerida.
4. Revisa el destino y confirma la aprobación con tu contraseña y el diálogo del sistema. La IA puede consultar el recibo mediante el identificador. Solo la consulta de una solicitud aprobada en una sesión de proyecto fijo incluye los nombres y las rutas de los vínculos autorizados.

| Herramienta | Entrada de ejemplo | Efecto tras la aprobación |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Genera 32 bytes aleatorios en VaultCenter, los guarda como 64 caracteres hexadecimales y vincula la variable. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Guarda y vincula el valor que tú indicas en la app. |
| `vaultcenter_import` | `{}` | Importa y vincula la selección hecha en la app. El agente no indica la ruta del archivo ni recibe la vista previa. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Vincula una clave del mismo espacio. La IA puede sugerir una referencia conocida, por ejemplo `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Consulta la solicitud en el mismo espacio, proyecto y entorno. No aprueba ni renueva la solicitud. |

Para generar, guardar o vincular una clave, elige un nombre de variable que aún esté libre en el entorno. La importación conserva los vínculos existentes y permite reutilizar referencias con el mismo valor. En la bóveda local, la vista previa compara hasta 60 claves para sugerir duplicados. En el espacio de AWS, la vista previa no recorre la bóveda en busca de valores iguales.

En la pantalla siguiente, la primera variable reutiliza una clave existente, la segunda crea una clave y la tercera queda fuera de la importación. El cliente MCP solo recibe los dos vínculos elegidos después de la aprobación.

![Vista previa de la importación en la aplicación con un proyecto ficticio y valores ocultos](../assets/images/pedidos-da-ia.png)

La solicitud puede estar pendiente (`pending`), en ejecución (`processing`), aprobada (`approved`), rechazada (`rejected`), caducada (`expired`), desactualizada (`stale`) o fallida (`failed`). Las solicitudes pendientes caducan a los 15 minutos. El límite es de 50 solicitudes abiertas por espacio. El recibo está disponible hasta 24 horas después de su creación. Si hay un fallo, comprueba la bóveda antes de repetir la operación.

Cambiar los vínculos revoca las autorizaciones de comandos en ese entorno. Reinicia el servidor MCP para trabajar con la nueva revisión. La sesión anterior aún puede consultar el recibo mediante el identificador. Las solicitudes no permiten leer valores, aprobar, listar claves, elegir archivos ni guardar valores recibidos por el protocolo.

## Probar con datos ficticios {#testar-com-dados-ficticios}

Instala la [CLI](cli.md), ejecuta `vaultcenter demo` una vez y registra un servidor local en el cliente MCP. El ejemplo siguiente usa el formato de los clientes con la sección `mcpServers`. Usa la ruta absoluta de la instalación de confianza del binario.

```json
{
  "mcpServers": {
    "vaultcenter-demo": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-w", "demo", "-p", "transcritor", "-e", "dev", "mcp", "--", "simular"]
    }
  }
}
```

Pide al agente que llame a `vaultcenter_status`. La demostración empieza con una variable. Ejecuta `vaultcenter -w demo save /demo/shared/openai --expected-version 1` en un perfil de demostración nuevo para simular una rotación. El siguiente diagnóstico identifica la referencia desactualizada. `vaultcenter_run` actualiza la versión sintética. Las cinco herramientas de la cola de aprobación solo aparecen en espacios locales o de AWS.

## Otras herramientas {#outras-ferramentas}

| Herramienta | Entrada | Efecto |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Devuelve `ok`, la cantidad y los nombres de las variables ausentes o desactualizadas. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Registra una solicitud nominal en la actividad local. No concede acceso ni envía mensajes. |
| `vaultcenter_run` | `{}` | Solo aparece cuando hay una tarea fija en la configuración. Devuelve éxito o fallo, sin la salida del proceso. |

Usa identificadores como `MODEL_KEY` en las solicitudes. La herramienta antigua `vaultcenter_request_access` solo crea un registro en la actividad. Para pedir un cambio con aprobación en la aplicación, usa las herramientas de la cola.

## Vincular una tarea {#vincular-uma-tarefa}

Elige un programa de duración limitada, sin entrada interactiva. Comprueba el repositorio, el ejecutable, los scripts y las dependencias. El comando recibe los valores en el entorno, igual que cualquier proceso hijo que los herede. Aun así podrá acceder a archivos y a la red según los permisos del sistema operativo.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Después, usa los mismos argumentos en la configuración del servidor.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

En cada ejecución, el núcleo verifica la revisión del proyecto, la identidad de la carpeta, el ejecutable y su SHA-256, los argumentos, las variables y el plazo. La aprobación vale 60 minutos por defecto. Define un intervalo de 1 a 1440 con `approve --ttl-minutes 15 -- ...`. Bloquear la ventana no cancela una autorización vigente. El servidor fija la revisión al arrancar. Si los vínculos cambian, reinicia MCP y revisa los permisos.

El proceso arranca con el entorno limpio, solo con las variables autorizadas y, en Unix, con un `PATH` fijo. El modo agente rechaza las variables de control, descarta los tres flujos del proceso y limita la ejecución a cinco minutos. El agente recibe solo el resultado. La operación queda registrada en el catálogo local.

Para impedir nuevas ejecuciones, ejecuta `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Revocar no cierra un proceso que ya haya recibido las variables. Cambiar los vínculos también invalida las aprobaciones anteriores.

## Frontera de confianza {#fronteira-de-confianca}

- Configura el servidor en una ubicación controlada por el propietario, fuera de repositorios de terceros. Usa un proceso por entorno y una identidad de AWS con el acceso mínimo.
- Si el agente también tiene acceso sin restricciones a la terminal, al perfil de AWS o a los archivos del usuario, podrá actuar fuera de las limitaciones del protocolo. Aísla al agente del usuario que mantiene las credenciales siempre que ese sea el riesgo.
- Usa `vaultcenter_run` solo con tareas de confianza. El servidor atiende una solicitud a la vez y espera a que termine la tarea o se alcance el límite de cinco minutos.
- La comunicación usa un mensaje JSON-RPC por línea, con un límite de 64 KiB por mensaje recibido. El cliente empieza con `initialize` y `notifications/initialized`. El servidor no abre ningún puerto de red.
