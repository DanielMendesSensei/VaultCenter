---
title: Seguridad
---

# Seguridad de VaultCenter

VaultCenter no cuenta con una certificación de seguridad independiente. Prueba la recuperación con datos ficticios antes de confiar en la bóveda. Para la AWS opcional, usa una identidad de desarrollo con el mínimo privilegio y separa cuentas, entornos y equipos.

## Límites de confianza {#limites-de-confianca}

- Usa tu propio usuario del sistema, el bloqueo de pantalla, el cifrado de disco y una sesión temporal de AWS. Evita la cuenta raíz. La app confía en el sistema operativo, en los binarios instalados, en los perfiles de AWS y en la integridad de la carpeta de los proyectos.
- La interfaz y la terminal usan el mismo verificador Argon2id con salt aleatorio y una contraseña de al menos 12 caracteres. La ventana se bloquea tras cinco minutos de inactividad y limita los intentos incorrectos. La CLI exige autenticación interactiva para escrituras, aprobaciones, comparaciones y exportaciones. Los metadatos, las solicitudes de acceso y las ejecuciones ya autorizadas siguen disponibles. Bloquear la ventana no revoca esos permisos.
- En la [bóveda local](local-vault.md), el sistema guarda la clave de cifrado. Otra aplicación con los mismos permisos del usuario puede tener acceso al llavero, a los archivos o a la sesión de AWS. Para agentes en los que no confíes, separa usuarios y credenciales y restringe el acceso al sistema de archivos. El protocolo MCP y el entorno reducido del proceso no son un sandbox.
- El catálogo contiene metadatos potencialmente sensibles, entre ellos los argumentos exactos de las tareas. No pongas nunca tokens, contraseñas ni valores de entorno en los nombres, las rutas ni los argumentos. Protege también las copias de seguridad y los manifiestos.
- El servidor MCP solo puede ejecutar una tarea fija aprobada de antemano. Si el agente tiene acceso independiente a la terminal, al perfil de AWS o a los archivos del usuario, esos accesos siguen disponibles fuera de MCP.
- En Linux, el [lanzador opcional de programas locales](local-apps.md) tiene aprobaciones propias, de 24 horas por defecto o hasta la revocación por elección explícita del propietario. No habilitan herramientas MCP. Un proceso de la misma cuenta puede invocar un perfil aprobado. Los adaptadores que reciben argumentos deben validarlos antes de iniciar la aplicación. Los archivos fijados se verifican por ruta y hash antes de la ejecución, sin garantía de inmutabilidad entre la comprobación y la apertura por parte del intérprete.
- Cada autorización identifica la bóveda, la revisión del proyecto, el entorno, los vínculos, la carpeta, el programa, su SHA-256 y los argumentos. El núcleo descarta las confirmaciones alteradas, repetidas o con más de cinco minutos. Los permisos duran de 1 a 1440 minutos, con 60 por defecto. Cambiar una clave mantiene el vínculo y permite que la tarea lea la nueva versión en la siguiente ejecución. Cambiar la carpeta o los vínculos invalida la aprobación.
- La verificación del ejecutable no cubre todo lo que este carga. Revisa los scripts, el código del proyecto, las bibliotecas y las dependencias. El programa y sus hijos pueden transmitir los valores. Revocar una tarea bloquea las nuevas ejecuciones, sin retirar los valores ya entregados. En Linux, los binarios ELF se inician mediante el descriptor comprobado. Los scripts siguen dependiendo de la integridad de la ruta.
- La demostración está disponible antes del desbloqueo. No uses en ella nombres ni otros datos privados.

## Rotación y sesiones temporales {#rotacao-e-sessoes-temporarias}

La [rotación](rotation.md) continúa con la ventana bloqueada cuando hay autorización y acceso al llavero. La bóveda autentica la política, la versión y, en el caso de los secretos internos, el conjunto de vínculos aprobado. Un nombre elegible no demuestra que la aplicación acepte una rotación. Planifica reiniciar todos los consumidores. La antigüedad local se calcula desde la última escritura en la bóveda, que puede ser posterior a la emisión original.

La integración opcional con OpenAI guarda una credencial administrativa cifrada fuera de las versiones de los proyectos y de la copia de seguridad portátil. Puede conceder un acceso amplio a la organización. Usa el mínimo privilegio disponible y prefiere identidades temporales siempre que sea posible. Las versiones emitidas para la aplicación entran en la copia de seguridad. Los registros de éxito son locales e indican la salida de un comando por proyecto y entorno. No demuestran el uso correcto de cada permiso ni la migración de procesos independientes. Los fallos con un resultado remoto incierto exigen conciliación en el proveedor.

La [sesión temporal de AWS](temporary-sessions.md) hereda los permisos de la identidad en IAM. El prefijo de Parameter Store no restringe la sesión entregada al programa. El proceso y sus descendientes pueden copiar las credenciales hasta que caduquen. Usa un rol específico para la tarea y revisa el ejecutable, el código cargado y los argumentos.

## Copia de seguridad automática opcional {#backup-automatico-opcional}

Al activar la [serie de copias de seguridad en S3](s3-backup.md), autorizas a un proceso local a leer y cifrar el contenido de toda la bóveda, incluidas las versiones anteriores, mientras el llavero esté disponible. La autorización es independiente de MCP y sigue activa hasta que se revoca. Un programa con acceso al llavero y a los archivos del usuario puede obtener la clave derivada de la serie.

El envío usa una credencial de IAM dedicada, guardada en el Secret Service. Concede solo la escritura sobre el objeto de destino y mantén el bucket privado y con versionado. Cada envío comprueba la cuenta y el principal en STS, el propietario del bucket, el checksum del archivo y la versión que devuelve S3. Quien obtenga la credencial de envío podrá escribir versiones nuevas y generar costes. Verifica las copias de seguridad periódicamente y desactiva la credencial en IAM cuando retires la instalación.

## Solicitudes de la IA {#pedidos-da-ia}

[MCP](agents.md) acepta solicitudes de generación, registro, importación y vínculo para el proyecto y el entorno configurados. Ninguna herramienta acepta un valor secreto o un archivo como entrada. El cliente puede sugerir una referencia dentro de la bóveda. Trata las solicitudes como propuestas de origen no verificado. Comprueba cada destino en la ventana nativa, incluso cuando reconozcas el nombre de la variable.

- La cola guarda metadatos en SQLite, entre ellos el identificador, la carpeta, la revisión, el plazo, la operación y la referencia sugerida. La consulta mediante MCP exige el identificador y la misma bóveda, proyecto y entorno. El recibo de aprobación incluye solo los vínculos seleccionados. Las entradas dejan de estar disponibles pasadas 24 horas y se limpian en el siguiente acceso a la cola. La actividad tiene una retención aparte.
- La vista previa individual de la importación y la aprobación exigen desbloqueo, contraseña y confirmación nativa. El núcleo comprueba la identidad de la carpeta y la revisión antes de escribir. Rechazar o cancelar la confirmación no crea claves. Al cancelar, la solicitud sigue pendiente hasta que se rechace, se apruebe o caduque.
- Una importación exige un archivo dentro del proyecto. La aplicación comprueba en memoria si el archivo ha cambiado desde la vista previa. Al autorizar la vista previa individual local, permites la comparación con hasta 60 claves. La vista previa en AWS solo compara valores del archivo. En la importación, la app comprueba los conflictos en las rutas seleccionadas y verifica los valores nuevos después de escribirlos.
- La tarjeta MCP Apps recibe el identificador de la solicitud, el estado, el vencimiento y, tras la aprobación, el recuento. El servidor valida la sesión y el destino antes de avisar a la ventana. La señal local contiene solo un UUID, caduca en un minuto y nunca desbloquea la aplicación. La ventana vuelve a comprobar la cola. Trata cualquier solicitud inesperada como no fiable.
- En el lote, la ventana desbloqueada puede leer archivos de los proyectos incluidos en la revisión para mostrar nombres y destinos. El núcleo calcula las sugerencias localmente, sin comparar los valores con la bóveda. La confirmación exige la contraseña y el diálogo del sistema para toda la selección. Acepta hasta 20 proyectos locales distintos en el entorno `dev`. Revisa todas las filas, incluidas las de otras solicitudes pendientes. La clasificación por nombre puede equivocarse y no sustituye a la revisión humana.
- Los identificadores de las vistas previas de lote son temporales y de un solo uso. La selección solo puede contener destinos ofrecidos en la vista previa. El núcleo vuelve a verificar las solicitudes, los archivos y las versiones antes de escribir. Un fallo durante la escritura puede dejar aprobados los proyectos anteriores. Las operaciones restantes se detienen. Comprueba el resultado por proyecto y las claves ya creadas antes de volver a intentarlo.
- La solicitud no sustituye claves ni redirige vínculos. Para evitar el acceso indirecto, VaultCenter impide crear mediante este flujo una ruta ausente que ya referencien proyectos del catálogo. No conoce consumidores externos al catálogo. Un vínculo autorizado podrá proporcionar la clave al proyecto en la siguiente ejecución autorizada.
- La solicitud caduca a los 15 minutos si está pendiente. Una operación que ya haya empezado puede terminar después del plazo. Tras una interrupción, la aplicación no repite escrituras por su cuenta. Comprueba la bóveda y los vínculos antes de hacer otra solicitud.

## Operaciones con valores reales {#operacoes-com-valores-reais}

- La bóveda local no hace llamadas a AWS. Cada espacio de AWS queda ligado a un perfil, una cuenta esperada, una región y un prefijo. STS y SSM reciben la misma credencial que resuelve el SDK en cada operación. Los permisos de IAM son la barrera efectiva. Consulta [AWS e IAM](aws.md).
- El listado usa metadatos. La lectura de valores ocurre en las operaciones que la requieren, como la comparación, la ejecución, la exportación, la restauración, la verificación de escritura y la comprobación de conflictos en la importación. Los valores pasan por la memoria de los componentes implicados. No hay garantía de que se borren las copias hechas por bibliotecas, el sistema operativo o el WebView.
- Mostrar y copiar vuelven a pedir la contraseña de la ventana. La revelación dura hasta 15 segundos y se oculta al perder el foco. La app intenta borrar una copia tras 30 segundos o al bloquear y salir, si el contenido sigue igual. Otros gestores pueden guardar el historial.
- La exportación crea un archivo nuevo en texto sin cifrar en la carpeta del proyecto, con permisos `0600` en Unix. Mantenlo fuera de Git y de los sincronizadores. La importación no borra el archivo original. Comprueba el formato de comillas y escapes del lector de destino. No ejecutes nunca un archivo de variables como si fuera un script.
- La importación local escribe el lote de valores en una transacción. El registro de los vínculos es un paso aparte. Si ese paso falla, comprueba las claves ya guardadas y vuelve a hacer la vista previa.
- En SSM, la creación usa `Overwrite=false`. Para cambiar una clave, la app consulta la versión antes de escribir, conserva el identificador de KMS y verifica la versión escrita volviendo a leerla. SSM no ofrece una operación atómica de comparación y cambio. Evita las ediciones simultáneas. Tras un fallo, consulta el historial antes de volver a intentarlo. Las importaciones de varias claves pueden completarse solo en parte.
- Restaurar crea otra versión del parámetro. La validez de la credencial depende de quien la emitió. Si sospechas una exposición, revócala en el origen, emite una sustituta y reinicia los consumidores. El aviso de 90 días es solo un recordatorio.
- La actividad guarda los últimos 200 eventos por bóveda y el usuario del sistema puede modificarla. Usa los controles de auditoría de la cuenta de AWS para una investigación independiente.

## Distribución {#distribuicao}

En la verificación local de la versión 0.7.0 del 15/12/2026, `cargo audit` registró tres alertas de mantenimiento en `Cargo.lock` para `zbus_names`, `zvariant` y `zvariant_derive`. El árbol de dependencias de la compilación para Linux x86-64 usa `dbus-secret-service` y excluye esas tres bibliotecas. Vuelve a comprobarlo al cambiar de plataforma o al habilitar el backend asíncrono del llavero.

Los paquetes oficiales se compilan y prueban localmente. Publicar una etiqueta o un pull request no dispara compilaciones. El archivo `SHA256SUMS` acompaña a la distribución para Linux. Descárgalo junto con los paquetes y ejecuta `sha256sum --check --ignore-missing SHA256SUMS` en la carpeta de las descargas. Compara el nombre y el resultado de cada archivo descargado.

Para quien mantenga un fork con GitHub Actions disponible, el flujo opcional `checks.yml` solo acepta una ejecución manual. Fija las acciones por commit, consulta npm y RustSec y prueba un llavero desechable. Una ejecución manual sobre la etiqueta de la versión también puede producir una atestación. La publicación local no recibe esa atestación. Comprueba el origen descrito en las notas de la versión.

Para un paquete distribuido con atestación, comprueba el archivo y la etiqueta esperada con GitHub CLI. Sustituye los campos por los de la versión que hayas descargado.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Compara el commit atestado con la revisión que pretendes instalar. Un checksum aislado confirma la integridad de la copia, pero no identifica a quien la produjo.

## Comunicar problemas {#comunicar-problemas}

Usa el [canal privado de seguridad de GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) para describir la versión, el impacto y una reproducción con datos ficticios. No publiques en las issues claves, identificadores de cuentas reales, archivos de configuración, bases de datos locales, logs completos ni capturas de perfiles personales.
