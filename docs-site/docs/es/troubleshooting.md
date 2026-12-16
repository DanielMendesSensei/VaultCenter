# Solución de problemas

Problemas habituales, qué significan y qué hacer. Si tu caso no está aquí, abre una [issue en GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) con datos ficticios. Para fallos de seguridad, usa el [canal privado](security.md#comunicar-problemas).

## Llavero no disponible {#chaveiro-indisponivel}

La bóveda local guarda la clave de cifrado en el llavero del sistema. En Linux, esto exige una sesión gráfica con Secret Service, como GNOME Keyring.

1. Comprueba que has iniciado sesión en la sesión gráfica, y no solo por SSH.
2. Desbloquea el llavero e inténtalo de nuevo.
3. Si la entrada del llavero ha desaparecido, no borres el catálogo ni reinstales la app: eso no recupera la clave. Conserva la carpeta antigua y restaura una copia de seguridad en una instalación separada, como muestra la [guía de la bóveda local](local-vault.md#recuperar-em-outro-computador).

## La app no se abre: versión de glibc {#o-app-nao-abre-versao-da-glibc}

Las compilaciones publicadas exigen glibc 2.39 o más reciente. Las distribuciones más antiguas muestran un error con `GLIBC_2.39 not found`. Actualiza la distribución o [compila desde el código](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Los paquetes RPM y DEB colocan la CLI en `/usr/lib/vaultcenter/bin`, fuera del `PATH`. Crea un enlace en `~/.local/bin`, como muestra la [instalación](install.md#instalar).

## El agente no ve las herramientas de VaultCenter {#o-agente-nao-ve-as-ferramentas}

Con el mapa privado de proyectos, el servidor MCP solo ofrece herramientas cuando el proceso empieza dentro de una carpeta registrada. Fuera del mapa se queda sin herramientas, a propósito.

- Comprueba que el cliente haya abierto la sesión en la carpeta del proyecto.
- Comprueba que la carpeta esté en `~/.config/vaultcenter/projects.json`.
- Después de cambiar vínculos, reinicia la sesión MCP. La sesión antigua sigue con la revisión anterior.

Los detalles están en [Agentes y MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## La solicitud de la IA ha desaparecido {#o-pedido-da-ia-sumiu}

Las solicitudes pendientes caducan a los 15 minutos. Vuelve a pedírselo al agente y abre **Solicitudes de la IA** en la bóveda correspondiente. Si la tarjeta de revisión no aparece en el chat, usa **Bóveda local → Solicitudes de la IA → Revisar lote**.

## La tarjeta aparece sin botones {#o-cartao-aparece-sem-botoes}

En las versiones 0.6.0 y 0.7.0, la tarjeta de la MCP App se queda parada en "Review in VaultCenter", sin **Revisar en este equipo**. El cliente bloquea el script de la tarjeta porque su hash en la política de seguridad (CSP) de la tarjeta estaba desactualizado en esas versiones. La versión 0.7.1 corrige el defecto: actualiza VaultCenter y reinicia el cliente de IA. Hasta que actualices, la solicitud sigue siendo válida: abre **Bóveda local → Solicitudes de la IA** en la app y aprueba desde ahí.

## El selector de proyecto no aparece {#o-seletor-de-projeto-nao-aparece}

El modo `--choose-project`, que se usa en clientes sin una carpeta fija como Claude Desktop, abre el selector mediante Zenity. Instala Zenity y comprueba que el cliente se ejecuta en tu sesión gráfica.

## `doctor` termina con código 2 {#doctor-termina-com-codigo-2}

El diagnóstico usa tres códigos de salida:

| Código | Significado |
| --- | --- |
| `0` | Todo al día. |
| `2` | Falta algún nombre o algún programa se ejecutó con una versión antigua. Reinicia el programa o comprueba los vínculos. |
| `1` | La consulta falló, por ejemplo por una sesión de AWS caducada. |

## La ejecución fue rechazada {#a-execucao-foi-recusada}

Una autorización cae cuando cambia la carpeta, un vínculo o el ejecutable. El núcleo compara el SHA-256 del ejecutable en cada ejecución, así que una actualización del programa también pide una nueva aprobación. Revisa el comando y autoriza de nuevo.

Fuera de una terminal interactiva, la ejecución se hace en modo restringido: sin entrada y sin salida, con un límite de cinco minutos.

## La sesión de AWS ha caducado {#a-sessao-aws-expirou}

Renueva el inicio de sesión del perfil con `aws sso login --profile <perfil>` o `aws login --profile <perfil>` e inténtalo de nuevo. Los perfiles que dependen de `credential_process` no se admiten, ni tampoco las regiones de China. Consulta [AWS Parameter Store](aws.md#perfis).

## La importación rechazó un valor {#a-importacao-recusou-um-valor}

La importación no sustituye un valor distinto que ya esté guardado en el destino. Elige otra ruta o comprueba cuál de los dos es el correcto antes de escribir una versión nueva. Si un fallo de red interrumpe varias creaciones en AWS, comprueba `list` y `audit` antes de repetir.

## Una traducción parece incorrecta {#uma-traducao-parece-errada}

Las traducciones de la app y de esta documentación se han hecho con IA y todavía no las han revisado hablantes nativos. En los diálogos de la app, el botón **English** muestra el texto de referencia. Antes de aprobar algo, comprueba la carpeta, el entorno, la acción y el destino. Las correcciones son bienvenidas; consulta [Idiomas](languages.md#como-contribuir).
