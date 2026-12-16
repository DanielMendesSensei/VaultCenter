---
title: Rotación y alertas
---

# Rotación y alertas en la bóveda local

La actualización mantiene las claves existentes. **Ninguna rotación automática viene activada.** VaultCenter muestra la antigüedad de las claves locales y te deja elegir una política para cada referencia. Conectar Parameter Store, por sí solo, no concede autorización para emitir ni revocar credenciales.

## Seguir los vencimientos {#acompanhar-vencimentos}

1. Abre **Bóveda local → Claves → Rotación y alertas** en la clave que quieras. Comprueba la ruta, la versión y las aplicaciones vinculadas.
2. Activa la programación y usa el recordatorio para credenciales emitidas por servicios externos. Define un intervalo de 1 a 365 días y una antelación menor que el intervalo. También puedes indicar el vencimiento de la versión actual en el proveedor.
3. Revisa los datos, escribe la contraseña local y aprueba la confirmación nativa. El historial de la política muestra los 50 eventos más recientes con fecha, resultado y versiones. El historial de valores se guarda aparte.

El siguiente aviso tiene en cuenta el primer plazo que llegue entre la antigüedad de la versión local y la fecha indicada. El cálculo de la antigüedad parte de la escritura local, que puede haberse producido después de la emisión. El vencimiento indicado vale hasta el final del día en la zona horaria local y deja de valer cuando la versión cambia. No esperes al último día para cambiar una credencial que pueda caducar antes. La pantalla también señala las referencias sin política a partir de los 83 días, con revisión a los 90 días. Es un aviso de antigüedad, sin borrar ni modificar valores.

## Generar un secreto de uso interno {#gerar-um-segredo-de-uso-interno}

Usa **Generar un nuevo secreto interno** solo si todas las partes de la integración leen la misma referencia y puedes reiniciarlas de forma coordinada. El último componente de la ruta debe ser `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` o `landing_bff_service_token`. El nombre es solo un filtro inicial. Comprueba la finalidad y el formato que exige el programa.

La opción genera 32 bytes aleatorios representados por 64 caracteres hexadecimales. La bóveda autentica la versión actual, escribe la candidata, la lee y comprueba el valor dentro de la misma transacción. Un error cancela la escritura. La revisión incluye los proyectos, los entornos y las variables vinculados. Los cambios en la versión o en los vínculos exigen una nueva revisión. Para adelantar la rotación, usa **Rotar ahora** en una política de generación ya aprobada.

**Reinicia los consumidores.** Los procesos existentes conservan el entorno antiguo. La comprobación local protege la escritura, pero no prueba servicios externos. Evita automatizar una integración que no tolere una transición entre versiones. Para JWT, cifrado de datos, webhooks, bases de datos y contraseñas de terceros, usa recordatorios y el procedimiento del emisor.

## OpenAI con cuenta de servicio {#openai-com-conta-de-servico}

Esta integración es opcional y exige una cuenta de servicio dedicada en un proyecto de OpenAI. Prefiere la [federación de identidad](https://developers.openai.com/api/docs/guides/workload-identity-federation) cuando tu entorno pueda prescindir de una credencial administrativa permanente. VaultCenter 0.7.0 usa la [Admin API](https://developers.openai.com/api/docs/guides/api-keys) para crear una referencia nueva. No adopta claves personales ni claves que ya existan. Comprueba los permisos de la organización y los límites de vigencia antes de activarla.

El ejemplo usa identificadores ficticios y concede solo la lectura de modelos. Para una aplicación real, revisa los ámbitos necesarios y repite `--scope` para cada permiso adicional. El rol de la cuenta y la clave deben permitir `api.model.read`. No pongas nunca la credencial administrativa en argumentos, archivos de proyecto ni en el chat.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Revisa el plan en la terminal local. La aprobación con `ATIVAR` y la contraseña de la bóveda autoriza la primera emisión de inmediato y las rotaciones siguientes. Introduce la clave administrativa solo en el campo oculto. Se guarda cifrada en esta instalación y queda fuera de los vínculos, de MCP y de la copia de seguridad portátil.
2. El cliente exige confirmar la vigencia, comprueba el proyecto, el titular y el estado, y prueba la autenticación listando modelos. Esa consulta no ejecuta inferencia. El proveedor puede omitir los ámbitos en la respuesta. Revisa también los permisos en el panel antes de cambiar una política de acceso.
3. Vincula `/local/managed/openai/exemplo` en la app. Prueba un comando autorizado en cada proyecto y entorno que ejercite de verdad la integración. En el lanzador local, usa una comprobación que reciba todos los vínculos. El primer ciclo espera al menos un vínculo y registros de éxito con la versión actual.
4. Al llegar el plazo, VaultCenter emite, valida y guarda otra versión. La anterior queda pendiente. Reinicia los demás procesos antes de terminar las comprobaciones. **Un comando con salida cero por proyecto y entorno no demuestra que todos los procesos hayan migrado.** Una nueva comprobación de la autenticación y de los vínculos precede a la revocación exclusiva de la clave anterior generada por VaultCenter.
5. El vencimiento en el proveedor sigue valiendo si el equipo se queda apagado, la red falla, el llavero está bloqueado o un consumidor queda pendiente. Elige una vigencia superior al intervalo, con margen suficiente para las pruebas. No habrá otra emisión mientras la rotación anterior esté pendiente.

### Interrumpir o conciliar un fallo {#interromper-ou-reconciliar-uma-falha}

Si el proveedor no confirma una emisión o una eliminación, la automatización interrumpe los nuevos intentos de esa operación. Comprueba en el panel la cuenta de servicio y el nombre `VaultCenter-<alias>-v<N>`. Una respuesta incompleta puede significar que se ha creado una clave. Identifica qué versión está en uso antes de retirar credenciales. No repitas nunca una emisión a ciegas.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

La desactivación exige confirmación y contraseña. Elimina la autorización administrativa local y conserva las claves ya emitidas. Para reiniciar después de desactivar, revisa el proveedor, usa otro alias y migra los vínculos. Tras restaurar una copia de seguridad en otra instalación, el historial cifrado sigue disponible sin importar las políticas ni las autorizaciones de la máquina anterior.

## Cuándo se ejecuta el programador {#quando-o-agendador-roda}

Con la aplicación de escritorio abierta, el programador consulta las políticas al iniciar y después cada 15 minutos. La ventana puede estar bloqueada. El llavero de la sesión debe estar disponible. Cerrar la aplicación detiene ese programador. En Linux, el temporizador opcional del usuario comprueba cada hora, incluso con la aplicación de escritorio cerrada. La actualización no instala ni activa ningún temporizador.

El comando `vaultcenter-rotate tick --notify` procesa las acciones autorizadas que ya han vencido. **Puede efectuar rotaciones reales.** La salida contiene solo recuentos. Las notificaciones opcionales usan `/usr/bin/notify-send`. Las dos formas de ejecución usan el mismo bloqueo para evitar ciclos simultáneos.

Para instalar el temporizador opcional con los archivos del paquete RPM o DEB, comprueba el contenido de las unidades antes de habilitarlas. En el paquete portátil, sustituye la primera línea por la carpeta extraída. Si ya hay un ejecutable con el mismo nombre en `~/.local/bin`, comprueba su origen antes de reemplazarlo.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Para detener el temporizador, ejecuta `systemctl --user disable --now vaultcenter-rotate.timer`. Desactiva también la política de cada clave para interrumpir la ejecución desde la aplicación de escritorio. El temporizador distribuido da por hecho la carpeta de datos predeterminada de Linux.

Consulta también las [sesiones temporales de AWS](temporary-sessions.md), las [capacidades por proveedor](providers.md) y los [límites de seguridad](security.md).
