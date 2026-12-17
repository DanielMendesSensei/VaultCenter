# Versiones

VaultCenter sigue el versionado semántico. Los paquetes de cada versión publicada están en la [página de versiones de GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), con el archivo `SHA256SUMS`. La 0.7.3 y la 0.7.2 salieron el 17/12/2026 y la 0.7.1 el 16/12/2026; las demás versiones de abajo salieron el 15/12/2026.

## 0.7.3 {#0-7-3}

Revisión de los mensajes de la app.

- Se revisaron los mensajes de la interfaz en 20 idiomas. Había palabras con otro sentido, frases que decían lo contrario del original y fragmentos escritos en la lengua estándar vecina en lugar de la variedad correspondiente.
- Las páginas de esta documentación se ajustan a las nuevas etiquetas en 16 idiomas.

Las traducciones aún no han pasado por hablantes nativos.

## 0.7.2 {#0-7-2}

Idiomas de la app y de la MCP App.

- La tarjeta de la MCP App aparece ahora en los 50 idiomas de la app. Sigue el idioma del cliente de IA y se escribe de derecha a izquierda en los idiomas que lo requieren.
- Se corrigieron las etiquetas de la interfaz en 46 idiomas. Había palabras con otro sentido, salidas de la traducción automática, y un mismo concepto con dos o tres nombres.
- El ejemplo del campo Proyecto, el comando `aws login`, el archivo `desktop.phc` y el número de versión ya no se traducen.

Las traducciones aún no han pasado por hablantes nativos. La tarjeta viene dentro de `vaultcenter`. Después de actualizar, reinicia el cliente de IA para que el proceso MCP cargue la versión nueva.

## 0.7.1 {#0-7-1}

Corrección de la MCP App.

- La tarjeta de revisión vuelve a funcionar en Claude y en Codex. En las versiones 0.6.0 y 0.7.0, el cliente bloqueaba el script de la tarjeta porque su hash en la política de seguridad (CSP) estaba desactualizado.
- La tarjeta pasa a llamarse MCP App y sigue el design system de la app.
- Una prueba nueva compara el hash del script con la CSP y con la versión publicada, para que el defecto no vuelva.

La tarjeta viene dentro de `vaultcenter`. Después de actualizar, reinicia el cliente de IA para que el proceso MCP cargue la versión nueva.

## 0.7.0 {#0-7-0}

Rotación y credenciales temporales.

- Alertas de vencimiento e historial por clave en **Bóveda local → Claves → Rotación y alertas**.
- Generación periódica de secretos internos compatibles, con política aprobada por clave.
- Rotación opcional de claves nuevas de cuentas de servicio de OpenAI.
- `vaultcenter-session`: sesiones AWS STS de 15 a 60 minutos para un programa aprobado en la terminal.
- Matriz de [capacidades por proveedor](providers.md).

Las autorizaciones de rotación y de sesión exigen confirmación local, fuera de MCP. Las claves importadas siguen teniendo solo recordatorios.

## 0.6.0 {#0-6-0}

Copia de seguridad automática en S3.

- Servicio opcional para Linux que envía una copia cifrada nueva con cada cambio en la bóveda.
- El instalador del servicio pasó a venir en el RPM, en el DEB y en el paquete completo.
- Corrección: las rutas largas dejaron de desbordar las filas de claves y proyectos.

## 0.5.0 {#0-5-0}

Revisión por chat y por lotes.

- Tarjeta MCP App que abre la revisión en la app y sigue el estado y el plazo de la solicitud, sin mostrar valores.
- Revisión por lotes de hasta 20 proyectos de desarrollo con una única contraseña y confirmación.
- `vaultcenter-app`: autorización de programas locales en Linux, separada de MCP.

## 0.4.0 {#0-4-0}

Idiomas y proyectos por carpeta.

- Interfaz en 50 idiomas, con cambio sin red.
- **Configuración → Acerca de VaultCenter**, con versión, licencia y código fuente.
- Mapa privado de proyectos para usar el mismo cliente MCP en varias carpetas, con registro aprobado en la app.

## 0.3.0 {#0-3-0}

Solicitudes de la IA.

- Cola **Solicitudes de la IA**: el agente pide generar, guardar, importar o vincular, y tú apruebas con la contraseña y la confirmación del sistema.
- Las solicitudes caducan a los 15 minutos. Cambiar los vínculos revoca las autorizaciones de ese entorno.

## 0.2.0 {#0-2-0}

Bóveda local por defecto. Versión interna, sin paquete publicado.

- Bóveda local cifrada con la clave en el llavero del sistema. AWS pasó a ser opcional.
- Copia de seguridad portátil protegida por una frase de recuperación.
- Las autorizaciones antiguas de programas reales caducan en la migración.

## 0.1.0 {#0-1-0}

Primera versión: aplicación de escritorio en Rust y Tauri, CLI y servidor MCP para organizar secretos de proyectos en AWS Parameter Store.
