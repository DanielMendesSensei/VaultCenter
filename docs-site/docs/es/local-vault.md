---
title: Bóveda local
---

# Bóveda local y recuperación

Para conectar programas de desarrollo en Linux, consulta las [autorizaciones locales de aplicaciones](local-apps.md).

## Primera apertura {#primeira-abertura}

Abre VaultCenter en tu sesión gráfica. La contraseña local, de al menos 12 caracteres, controla el desbloqueo y las operaciones protegidas. El sistema operativo guarda una clave de cifrado aleatoria para cada instalación. La aplicación no exige registro, servidor ni perfil de AWS. Es posible que el primer acceso a la bóveda te pida desbloquear el llavero de la sesión.

| Sistema | Servicio de llavero | Validación |
| --- | --- | --- |
| Linux | Secret Service mediante la sesión D-Bus, como GNOME Keyring | Probado en Fedora |
| macOS | Keychain | Integración configurada, prueba nativa pendiente |
| Windows | Administrador de credenciales | Integración configurada, prueba nativa pendiente |

Si el llavero no está disponible, comprueba el inicio de sesión en la sesión gráfica, desbloquea el llavero e inténtalo de nuevo. La aplicación se niega a guardar valores sin protección. Si la entrada original del llavero ha desaparecido, conserva la carpeta antigua y usa una copia de seguridad en otra instalación. Borrar el catálogo o reinstalar la aplicación no recupera la clave.

## Crear una copia {#criar-uma-copia}

1. Selecciona **Bóveda local** y abre **Configuración → Crear copia de seguridad**.
2. Confirma la contraseña local. Elige una frase de recuperación larga y exclusiva, de al menos 16 caracteres, y confírmala.
3. Elige un archivo nuevo con la extensión `.vcbackup`. Guarda la copia en otro dispositivo y la frase por separado. Actualiza la copia después de cambiar claves.
4. Para probarla, restaura la copia en una bóveda vacía. Comprueba la cantidad de claves y las versiones en el historial.

El archivo contiene rutas, valores, números de versión y fechas de todas las versiones locales. Quedan fuera de la copia los perfiles de AWS, los parámetros de SSM, la clave del sistema, el verificador de la contraseña, los eventos, las carpetas, los proyectos, los vínculos y los comandos autorizados. Usa el [manifiesto de referencias](cli.md#transportar-apenas-referencias) si también necesitas trasladar vínculos. Revisa cada proyecto antes de volver a autorizar comandos.

## Recuperar en otro equipo {#recuperar-em-outro-computador}

Configura la contraseña de la nueva instalación. En la pantalla de la bóveda local vacía, elige **Restaurar copia de seguridad**. Escribe la contraseña de esta instalación y la frase que protegió la copia. Selecciona el archivo y confirma. La restauración comprueba la autenticidad del archivo, vuelve a cifrar todas las versiones con la clave del destino y escribe el conjunto en una sola transacción. Una frase incorrecta, un archivo dañado o una bóveda que ya tiene claves interrumpen la operación.

Si el equipo original perdió el acceso al llavero, conserva los archivos antiguos. Puedes abrir otra instalación sin sobrescribirlos. En Linux, elige un directorio nuevo y usa siempre la misma ruta absoluta cuando vuelvas a esa instalación.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

La contraseña de VaultCenter, el archivo de la base de datos o una copia sin la frase no bastan para recuperar los valores. No publiques la copia de seguridad, aunque esté cifrada.

## Copias automáticas en Linux {#copias-automaticas-no-linux}

El [servicio opcional para S3](s3-backup.md) genera copias recuperables con la misma frase de la serie. Para activarlo hacen falta una copia reciente, la contraseña local y una autorización independiente en la terminal. El servicio debe instalarse y configurarse por separado.

## Actualizar desde la versión 0.1 {#atualizar-da-versao-0-1}

La app conserva los registros de cuentas, los proyectos, las referencias y la contraseña. La bóveda local empieza vacía. Si `local` ya era el nombre de una cuenta de AWS, la aplicación elige el siguiente nombre libre, como `local-2`. En la CLI, omitir `-w` elige siempre la bóveda del dispositivo. Las rutas locales empiezan por `/local/`.

La primera apertura del catálogo elimina las aprobaciones antiguas de comandos reales y limita el historial a los últimos 200 eventos por bóveda. Es posible que los permisos de la base de datos sintética de la demostración pasen de 0644 a 0600. Para un catálogo real restaurado en Linux, la app exige una carpeta privada del usuario, normalmente 0700, y archivos privados, normalmente 0600. Comprueba el propietario y el origen de una copia de seguridad antes de corregir permisos. No se aceptan enlaces a esos archivos.

## Formato de la versión 1 {#formato-da-versao-1}

Los valores en SQLite usan XChaCha20-Poly1305 con una clave de 256 bits y un nonce aleatorio de 192 bits por escritura. La autenticación asocia cada valor con la identidad de la instalación, la ruta, la versión y la fecha. Los nombres, las versiones y las fechas son visibles en la base de datos local. La verificación protege los registros leídos, pero no impide que alguien con control del disco borre un archivo o vuelva a colocar una versión anterior de toda la base de datos.

La copia de seguridad, de hasta 64 MiB, empieza con `VCBACK01`, un salt de 16 bytes y un nonce de 24 bytes. El salt se sortea en cada copia manual y una vez por serie automática. Cada archivo recibe un nonce aleatorio nuevo. El perfil Argon2id v19 usa 64 MiB, tres iteraciones, una vía y una salida de 32 bytes. Todo el contenido se autentica con XChaCha20-Poly1305. La aplicación abre el archivo en memoria y no escribe ningún archivo temporal de texto sin cifrar.
