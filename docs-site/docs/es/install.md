# Instalación

VaultCenter se distribuye para Linux x86-64. Los paquetes están en la [página de versiones de GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), siempre con un archivo `SHA256SUMS` para comprobar las descargas.

!!! tip "¿Prefieres que la IA lo instale?"
    Si usas un agente que ejecuta comandos, como Claude Code o Codex, copia la [solicitud de instalación](ai-setup.md) y pégala en la conversación. El agente sigue los pasos de esta página y se detiene donde solo puedes actuar tú.

## Requisitos {#requisitos}

| Elemento | Para qué sirve |
| --- | --- |
| Linux x86-64 con glibc 2.39 o más reciente | Las compilaciones publicadas exigen esa versión. Fedora 40+, Ubuntu 24.04+ y Debian 13+ la cumplen. |
| Sesión gráfica con Secret Service desbloqueado, como GNOME Keyring | Guarda la clave de cifrado de la bóveda local. Sin llavero, la app se niega a guardar valores. |
| Zenity | Ventanas de confirmación del sistema y selector de proyecto de MCP. Los paquetes RPM y DEB ya lo instalan como dependencia. |
| AWS CLI v2 (opcional) | Solo para conectar cuentas de AWS, listar perfiles y abrir el inicio de sesión. |
| Python 3 y systemd de usuario (opcional) | Solo para la [copia de seguridad automática en S3](s3-backup.md) y para el [lanzador de programas locales](local-apps.md). |

## Elegir el paquete {#escolher-o-pacote}

| Archivo | Contenido |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Aplicación de escritorio para Fedora y derivadas. Incluye también la CLI y los programas opcionales en `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | El mismo contenido para Debian y Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Paquete completo sin instalador: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, scripts de S3 y unidades de systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | La MCP App como plugin local para Codex y ChatGPT Desktop. En Claude, la misma tarjeta llega desde el servidor `vaultcenter mcp`, sin paquete adicional. Consulta [Agentes y MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Sumas de verificación de todos los archivos anteriores. |

## Comprobar las descargas {#conferir-os-downloads}

Descarga `SHA256SUMS` en la misma carpeta que los paquetes y ejecuta:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Cada archivo descargado tiene que aparecer con `OK`. La suma confirma que la copia está íntegra, pero no dice quién la produjo. Los paquetes los compila localmente el autor y no tienen firma digital. La sección [Distribución](security.md#distribuicao) explica cómo comprobar una atestación cuando exista.

## Instalar {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian y Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "Paquete completo (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Comprueba que `~/.local/bin` esté en el `PATH`. La aplicación de escritorio se abre con `vaultcenter-desktop`.

Cambia `0.7.3` por la versión que hayas descargado. Después de instalar, abre VaultCenter desde el menú de aplicaciones y sigue los [primeros pasos](quickstart.md).

!!! note "CLI en los paquetes RPM y DEB"
    Los paquetes del sistema colocan la CLI en `/usr/lib/vaultcenter/bin`, fuera del `PATH`. Para usar `vaultcenter` en la terminal, crea un enlace en tu carpeta personal:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Actualizar {#atualizar}

Instala el paquete nuevo sobre el anterior. El catálogo, la contraseña, los proyectos y los vínculos siguen donde estaban. Antes de una actualización grande, crea una [copia de seguridad cifrada](local-vault.md#criar-uma-copia). Las notas de cada versión están en [Versiones](releases.md).

## Dónde se guardan los archivos {#onde-ficam-os-arquivos}

En Linux, el catálogo está en `~/.local/share/vaultcenter`, o en `$XDG_DATA_HOME/vaultcenter` cuando esa variable está definida. Para mantener dos instalaciones separadas, define `VAULTCENTER_HOME` con una ruta absoluta antes de abrir la app o la CLI. La [guía de la bóveda local](local-vault.md#recuperar-em-outro-computador) incluye un ejemplo.

## Compilar desde el código {#compilar}

Instala Rust estable, Node.js 22.12 o posterior de la serie 22 y los [requisitos previos de Tauri 2](https://v2.tauri.app/start/prerequisites/). En Linux, instala además los archivos de desarrollo de D-Bus, WebKitGTK 4.1 y GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Para generar los paquetes de Linux x86-64, ejecuta lo siguiente en la raíz del proyecto. Las variables de mapeo evitan que la ruta de tu carpeta personal quede grabada en los binarios.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Los ejecutables quedan en `target/release`. La carpeta `$out` recibe los cuatro paquetes y el `SHA256SUMS`. Para compilar solo la CLI, sin la aplicación de escritorio:

```sh
cargo install --locked --path cli
```

## Desinstalar {#desinstalar}

El nombre del paquete en el sistema es `vault-center`. Elimínalo con `sudo dnf remove vault-center` o `sudo apt remove vault-center`. El catálogo de `~/.local/share/vaultcenter` y la entrada del llavero permanecen en el equipo. Antes de borrar esa carpeta, comprueba que tienes una copia de seguridad recuperable: sin ella, los valores no vuelven.
