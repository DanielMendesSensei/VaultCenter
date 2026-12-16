---
title: Inicio
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Una clave para varios proyectos, sin `.env` repartidos por el disco

VaultCenter guarda los secretos de desarrollo en tu equipo, cifrados con el llavero del sistema, y entrega cada valor solo al programa que hayas autorizado. Cuando necesites compartirlos con un equipo, conecta AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Instalar](install.md){ .md-button .md-button--primary }
[:lucide-bot: Instalar con tu IA](ai-setup.md){ .md-button }
[:lucide-circle-play: Primeros pasos](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Pantalla de claves de VaultCenter: la clave de OpenAI está en la versión 2 y alimenta dos proyectos, uno actualizado y otro todavía en la versión 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Versión 0.7.1 · Linux x86-64 · licencia MIT</span>

## Qué puedes hacer {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Bóveda local**

    ---

    Crea claves, importa un `.env` y guarda cada versión con XChaCha20-Poly1305. Funciona sin conexión y no pide cuenta en ningún sitio.

    [Bóveda local y recuperación](local-vault.md)

-   :lucide-folder:{ .lg } **Proyectos y vínculos**

    ---

    Enlaza la misma clave con varios proyectos, cada uno con el nombre de variable que espera su programa, y comprueba cuáles siguen usando la versión antigua.

    [Conceptos](concepts.md)

-   :lucide-bot:{ .lg } **Solicitudes de la IA**

    ---

    El agente pide generar, guardar, importar o vincular una clave mediante MCP. Tú apruebas en la app, con la contraseña y la confirmación del sistema. El valor nunca pasa por el chat.

    [Agentes y MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Rotación y alertas**

    ---

    Recibe recordatorios de vencimiento, genera secretos internos nuevos cada cierto tiempo y renueva claves de cuentas de servicio de OpenAI.

    [Rotación y alertas](rotation.md)

-   :lucide-cloud:{ .lg } **AWS opcional**

    ---

    Conecta un prefijo de Parameter Store por perfil, cuenta y región, o entrega a un programa una sesión de AWS que caduca en minutos.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Copia de seguridad cifrada**

    ---

    Genera una copia protegida por una frase de recuperación y, en Linux, envía una copia nueva a tu bucket de S3 con cada cambio.

    [Copia de seguridad automática en S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    La CLI `vaultcenter` usa la misma bóveda que la app: importa, vincula, comprueba versiones y ejecuta tareas autorizadas.

    [VaultCenter en la terminal](cli.md)

-   :lucide-languages:{ .lg } **50 idiomas**

    ---

    La interfaz sigue el idioma del sistema y funciona sin red. Esta documentación acompaña a los mismos idiomas.

    [Idiomas](languages.md)

</div>

## Cómo funciona {#como-funciona}

1. **Guardas la clave una sola vez.** El valor queda cifrado en la bóveda local. La clave de cifrado vive en el llavero del sistema, fuera de la base de datos.
2. **Cada proyecto apunta a ella.** El editor recibe `MODEL_KEY` y el indexador recibe `API_KEY`, ambas leídas de `/local/shared/model`.
3. **Solo el programa autorizado recibe el valor.** Compruebas el ejecutable, la carpeta y los argumentos, autorizas y ejecutas. En la siguiente ejecución el programa ya recibe la versión nueva de la clave.

!!! tip "Sin credenciales para probarlo"
    En la primera pantalla de la app, elige **Probar con datos de ejemplo**. La demostración usa valores ficticios, no llama a AWS y no inicia programas. Tienes el paso a paso en [Primeros pasos](quickstart.md#experimentar-com-dados-de-exemplo).

## Antes de usarlo con datos reales {#antes-de-usar-com-dados-reais}

La aplicación de escritorio se ha probado en Fedora 44 x86-64. Windows y macOS aún no se han validado. Un programa autorizado puede leer y transmitir las variables que recibe, así que autoriza solo lo que hayas revisado. Lee el [modelo de seguridad](security.md) antes de poner secretos de producción en la bóveda.
