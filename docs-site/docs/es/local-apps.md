---
title: Programas locales
---

# Programas locales en Linux

El binario opcional `vaultcenter-app` inicia programas ligados a proyectos de desarrollo de la bóveda local. La revisión la hace el propietario de la bóveda en una terminal. Este permiso es independiente de las aprobaciones de comandos de MCP y no añade herramientas al servidor MCP.

## Antes de usarlo {#antes-de-usar}

Úsalo solo en una sesión personal y con un adaptador cuyo código hayas revisado. Cada adaptador es un programa local en Python. Recibe los valores de las variables mediante el entorno. El código de la aplicación y los procesos hijos pueden tener acceso a las credenciales. Elige solo los nombres necesarios y quita las variables del entorno de los subprocesos que no las usen. Cualquier proceso del mismo usuario que pueda ejecutar el lanzador puede solicitar un perfil autorizado. Protege también esa cuenta del sistema.

El lanzador verifica la ruta, la identidad de la carpeta, los vínculos, el intérprete, el adaptador y los archivos que figuran en el perfil. La verificación no cubre automáticamente todas las dependencias ni impide que otro proceso de la misma cuenta cambie archivos al mismo tiempo. Usa carpetas privadas y evita proyectos que ejecuten código de terceros sin revisar. El aislamiento de red debe implementarse en el verificador de cada proyecto. La opción `check` cierra la entrada estándar y descarta las salidas.

## Preparar un perfil {#preparar-um-perfil}

Compila con `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Instala el binario en una carpeta personal protegida. Crea una carpeta privada en `~/.local/lib/vaultcenter/consumers/` para tus adaptadores. Cada archivo debe tener permiso `0600` o `0700`. El Python del sistema ejecuta el archivo con `-I -B`. No hay intérprete de comandos entre el lanzador y el adaptador.

Guarda el plan en un JSON privado, fuera del repositorio. Usa rutas absolutas reales. El ejemplo da por hecho que el proyecto ya está registrado en el entorno `dev`.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

Si el campo `names` falta o está vacío, incluye todos los vínculos. El campo `source` indica el archivo usado en la comparación inicial. Con `forward` activado, el adaptador debe validar los argumentos antes de usarlos. No aceptes nunca un programa arbitrario, un comando de shell, un directorio de plugins ni un archivo de configuración elegido por quien llama. No incluyas credenciales en los argumentos.

## Comprobar y autorizar {#conferir-e-autorizar}

En la aprobación local, escribe `ATIVAR` y usa la contraseña de VaultCenter. Lo que escribes queda oculto. Puedes intentarlo hasta tres veces por revisión o pulsar Intro con el campo vacío para cancelar.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

La opción `--compare` comprueba los valores vinculados en la bóveda y en el archivo original antes de registrar las autorizaciones. Una diferencia cancela el lote. Una prueba útil debe abrir el cargador de la aplicación con una copia privada de la configuración sin las líneas migradas. Comprueba el resultado antes de quitar esas líneas del original. Guarda una copia cifrada y repite la prueba después del cambio.

Para incluir los perfiles de uso normal, revisa el mismo plan y aprueba sin `--checks-only`. La validez predeterminada es de 24 horas. La opción explícita `--until-revoked` mantiene los perfiles autorizados hasta que se revoquen o cambien los vínculos. Una vez limpios los archivos, omite `--compare` al renovar. Una modificación en un archivo fijado impide la ejecución hasta que se haga una nueva revisión.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

La revocación afecta a las ejecuciones nuevas. Los procesos existentes pueden continuar con las credenciales anteriores hasta que se reinicien. Los perfiles no viajan en la copia portátil de la bóveda. Conserva el plan y los adaptadores por separado y revisa los permisos al recuperar una instalación.

## Añadir identificadores después de la migración {#acrescentar-identificadores-depois-da-migracao}

Cuando un identificador público tiene el mismo texto que una credencial de prueba, mantén referencias distintas. Así, cambiar la credencial no altera el identificador. Prepara un plan con todos los perfiles de un único proyecto, la misma carpeta y el mismo archivo de origen. Usa `review` antes de `approve` con la opción `--add-id=EXAMPLE_CLIENT_ID`. La opción puede repetirse para nombres que terminen en `_CLIENT_ID` o `_ACCESS_KEY_ID`. Cada variable recibe una referencia propia en `/local/<projeto>/dev/`.

La revisión muestra los nombres y los destinos. El archivo debe seguir igual hasta la confirmación. La nueva revisión del proyecto invalida las autorizaciones anteriores y registra solo los perfiles aprobados. La operación no elimina líneas del archivo de origen. Repite las pruebas con la configuración limpia antes de editar el archivo. Actualiza los manifiestos y las copias después del cambio.
