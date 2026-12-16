---
title: Sesiones AWS temporales
---

# Sesiones AWS temporales para una tarea local

`vaultcenter-session` entrega credenciales temporales a un programa elegido por el propietario de la bóveda. Usa el perfil, la cuenta y la región de un [espacio de AWS ya conectado](aws.md). Funciona desde la terminal, sin herramienta de ejecución en MCP y sin crear una clave en la bóveda, en SSM ni en un archivo `.env`.

## Cuándo usarlo {#quando-usar}

Úsalo para una tarea corta cuyo resultado se pueda verificar por el código de salida o por el efecto esperado en el servicio. El programa se ejecuta en la carpeta actual, sin entrada estándar, salida estándar ni salida de error. VaultCenter informa del código de salida. No lo uses con servicios que deban funcionar de forma continua ni con una terminal interactiva.

Compila con `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Los ejemplos usan nombres ficticios. Sustituye el espacio, el rol y la ruta por el programa instalado.

### Asumir un rol durante 15 minutos {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

El rol debe existir en la cuenta del espacio y permitir que el principal del perfil lo asuma. Elige un rol con los permisos mínimos de la tarea. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) emite una sesión nueva tras la aprobación. En este comando, el valor predeterminado es de 15 minutos y el límite es de 60. Una credencial permanente del perfil puede firmar la solicitud a STS, pero nunca se entrega al programa. No se crea ningún rol ni se modifica ninguna política de IAM.

### Reutilizar el tiempo restante de una sesión de perfil {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Sin `--role-arn`, el perfil debe proporcionar una credencial temporal con token, un vencimiento conocido y una validez restante de entre 30 segundos y 60 minutos. Si la sesión de SSO dura más, usa un rol de menor duración. El comando no abre el navegador, no renueva el inicio de sesión de forma interactiva ni acepta una credencial permanente como alternativa.

## Qué comprobar antes de aprobar {#o-que-conferir-antes-de-aprovar}

1. Revisa la cuenta, el perfil, la región, el rol o el modo de sesión, la carpeta, el ejecutable, el SHA-256 y los argumentos. No pongas secretos en los argumentos. Aparecen en la revisión y pueden quedar guardados en el historial de la terminal.
2. Escribe `EXECUTAR` y la contraseña local de VaultCenter. La revisión caduca a los cinco minutos y vale una sola vez. El programa se vuelve a comprobar antes de iniciarse. Una nueva ejecución exige otra autorización.
3. Comprueba el código de salida. El evento `awsSession` registra el espacio, la región, la hora y el resultado después del intento, sin los argumentos ni los valores de las credenciales.

El cliente consulta [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) para confirmar la cuenta de origen. Cuando hay un rol, verifica también la identidad de la nueva sesión con las credenciales emitidas. Una cuenta distinta, un rol que no coincide, la falta del token, una clave permanente, un vencimiento desconocido o una duración fuera del intervalo interrumpen la operación.

El programa recibe `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` y `AWS_DEFAULT_REGION` en un entorno limpio. La consulta a los metadatos de EC2 y las sustituciones de endpoint por configuración quedan desactivadas. El perfil de origen y las demás claves de la bóveda no se inyectan. El lanzador limita la espera al plazo restante de la sesión e intenta cerrar la tarea al llegar a ese límite. AWS aplica el vencimiento efectivo.

**El programa y sus descendientes pueden usar o copiar las credenciales.** Ejecuta solo código de confianza. La revisión del ejecutable no verifica las dependencias, los scripts pasados como argumentos ni los accesos que haga el propio programa. El prefijo de SSM del espacio restringe las operaciones de VaultCenter, no los permisos de la sesión en IAM. Cerrar la tarea no revoca la sesión en AWS. La credencial puede seguir siendo válida hasta que caduque.

## Amazon Bedrock {#amazon-bedrock}

Un programa que use un SDK de AWS con autenticación SigV4 puede usar la sesión anterior, siempre que el rol permita la operación y el modelo. Un cliente que exija `AWS_BEARER_TOKEN_BEDROCK` necesita otro formato. AWS ofrece un [generador oficial de tokens de corta duración para Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) para Python, JavaScript y Java. Un consumidor compatible puede llamar al generador en memoria a partir de la sesión temporal. El token hereda los permisos del principal y caduca, como máximo, con la sesión de origen. VaultCenter no convierte la clave permanente de Bedrock ni guarda el token generado.
