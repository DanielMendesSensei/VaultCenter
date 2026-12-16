# Primeros pasos

Esta guía te lleva desde el primer desbloqueo hasta un programa que recibe la clave correcta. Son unos diez minutos. Si prefieres ver la app en funcionamiento antes, empieza por la [demostración con datos de ejemplo](#experimentar-com-dados-de-exemplo).

## Crear la contraseña local {#criar-a-senha-local}

Abre VaultCenter en tu sesión gráfica y crea una contraseña de al menos 12 caracteres. Desbloquea la ventana y protege las operaciones sensibles, tanto en la app como en la terminal. Si ya usabas la versión 0.1, entras con la misma contraseña.

En el primer arranque, el idioma sigue al del sistema. Para cambiarlo, usa el selector de la propia pantalla de acceso o, más adelante, **Configuración**.

## Guardar la primera clave {#guardar-a-primeira-chave}

1. En la **Bóveda local**, abre **Claves** y haz clic en **Nueva clave**. Con la bóveda vacía, el botón se llama **Crear clave**.
2. En **Ruta en la bóveda**, elige un nombre que indique para qué sirve la clave, por ejemplo `/local/shared/model`. Pega el valor en **Valor de la clave**.
3. Guarda. La clave aparece en la lista con la versión `v1`.

Para comprobar el valor más tarde, **Mostrar clave** enseña el contenido durante 15 segundos, y **Copiar clave** intenta borrar la copia del portapapeles a los 30 segundos. Ambas acciones piden la contraseña local.

Para traer un archivo entero, usa **Importar archivo .env**. La app muestra los nombres, señala los duplicados y te deja elegir el destino de cada variable. El archivo original se queda donde está, y la importación se niega a sustituir un valor distinto que ya esté guardado.

!!! warning "El llavero tiene que estar disponible"
    En Linux, la bóveda usa el Secret Service de la sesión, como GNOME Keyring. Si la app avisa de que el llavero no está disponible, desbloquéalo e inténtalo de nuevo. Consulta [Solución de problemas](troubleshooting.md#chaveiro-indisponivel).

## Vincular la clave a un proyecto {#ligar-a-chave-a-um-projeto}

1. En **Proyectos**, registra la carpeta del proyecto y el entorno, normalmente `dev`.
2. Haz clic en **Vincular** y asocia el nombre que espera el programa, como `MODEL_KEY`, con la ruta `/local/shared/model`.
3. Repite el proceso en otro proyecto si quieres. Cada proyecto puede usar un nombre distinto para la misma clave.

| Proyecto | Variable recibida | Origen |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/local/shared/model` |
| Indexador | `API_KEY` | `/local/shared/model` |

## Autorizar y ejecutar {#autorizar-e-executar}

VaultCenter solo entrega valores a un comando que hayas revisado. Comprueba el ejecutable, la carpeta y los argumentos antes de autorizar. La autorización dura un tiempo limitado y caduca sola si cambias la carpeta o los vínculos del proyecto.

Desde la terminal, el flujo queda así:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

El programa recibe las variables en el entorno. Cuando la clave gane una versión nueva, la recibirá en la siguiente ejecución. El comando `vaultcenter -p editor doctor` señala quién sigue con la versión antigua. Encontrarás los detalles en [VaultCenter en la terminal](cli.md#autorizar-e-executar).

## Crear la primera copia de seguridad {#criar-o-primeiro-backup}

Abre **Configuración → Crear copia de seguridad**, confirma la contraseña y elige una frase de recuperación de al menos 16 caracteres. Guarda el archivo `.vcbackup` en otro dispositivo y la frase en otro lugar.

!!! danger "La contraseña sola no recupera nada"
    Los valores dependen de la clave guardada en el llavero del sistema. Si el llavero original se pierde y no hay una copia de seguridad recuperable, la contraseña de VaultCenter no devuelve los valores. La [guía de la bóveda local](local-vault.md#criar-uma-copia) explica cómo probar la recuperación.

## Probar con datos de ejemplo {#experimentar-com-dados-de-exemplo}

En la primera pantalla, elige **Probar con datos de ejemplo**. La demostración usa valores sintéticos, no llama a AWS, no abre archivos de secretos y no inicia programas.

1. Selecciona **OpenAI**. Los dos proyectos usan la misma clave con nombres distintos.
2. Haz clic en **Simular rotación**. La versión de la clave avanza y los dos proyectos quedan marcados como desactualizados.
3. Haz clic en **Reiniciar** en un solo proyecto. Compara las versiones y abre **Historial** para simular una restauración.

La demostración conserva su estado entre sesiones. El mismo escenario existe en la terminal:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Siguientes pasos {#proximos-passos}

- Aprende el vocabulario de la app en [Conceptos](concepts.md).
- Conecta una cuenta de AWS para compartir claves con el equipo en [AWS Parameter Store](aws.md).
- Deja que un agente de IA pida claves sin ver los valores en [Agentes y MCP](agents.md).
- Configura recordatorios de vencimiento en [Rotación y alertas](rotation.md).
