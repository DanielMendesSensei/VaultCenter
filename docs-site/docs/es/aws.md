---
title: AWS Parameter Store
---

# AWS Parameter Store

La bóveda local basta para quien trabaja solo. Para compartir claves con un equipo, conecta un prefijo de AWS Systems Manager Parameter Store. VaultCenter trabaja con parámetros jerárquicos de tipo `SecureString` y nunca transfiere valores entre la bóveda local y AWS.

## Conectar desde la app {#conectar-pelo-app}

1. Configura un perfil de AWS CLI v2 con [acceso limitado al prefijo del proyecto](#exemplo-de-politica-de-leitura). Abre el selector de bóvedas y elige conectar una cuenta. Selecciona el perfil y la región.
2. Comprueba la cuenta que ha identificado STS. Ponle un nombre a la bóveda e indica una carpeta, por ejemplo `/equipe/dev`. Usa bóvedas distintas para la cuenta personal y la de la organización.
3. En **Claves**, elige un parámetro existente o crea un `SecureString`. En **Proyectos**, registra la carpeta y el entorno. Usa **Vincular** para asociar la ruta con el nombre que espera el programa.
4. Para migrar desde un archivo, abre **Importar archivo .env**. Revisa los nombres, los duplicados y los destinos. El archivo original se conserva, y la importación se niega a sustituir un valor distinto.
5. Autoriza un comando de confianza y ejecútalo. El proceso recibe las variables en el entorno y, en la siguiente ejecución, las versiones actualizadas.

Un único parámetro puede servir a más de un proyecto de la misma bóveda.

| Proyecto | Variable recibida | Origen en SSM |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indexador | `API_KEY` | `/equipe/dev/shared/model` |

La comparación de duplicados es opcional y se hace en memoria. La consulta normal de claves recupera solo metadatos. El historial permite restaurar una versión anterior como versión nueva. Cambiar el valor en SSM no emite ni revoca la clave en el proveedor externo. Los mismos pasos desde la terminal están en [VaultCenter en la terminal](cli.md#conectar-uma-conta).

## Encontrar los parámetros en la consola {#encontrar-os-parametros-no-console}

Parameter Store forma parte de AWS Systems Manager (SSM). En la [consola de Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/), elige la misma cuenta y la misma región de la bóveda y abre **Parameter Store**.

## Perfiles {#perfis}

Usa una identidad de desarrollo con permisos limitados. Para IAM Identity Center, configura el perfil con `aws configure sso` y renueva la sesión con `aws sso login --profile equipe-dev`. Los perfiles de inicio de sesión por la consola usan `aws login --profile equipe-dev` cuando son compatibles con tu instalación de AWS CLI v2.

La aplicación de escritorio usa la AWS CLI que esté en el `PATH` para enumerar perfiles y abrir el inicio de sesión. El SDK de Rust resuelve el perfil seleccionado y comprueba la cuenta mediante STS. Los perfiles que dependen de `credential_process` no se admiten. Usa regiones comerciales de la partición `aws`. Los endpoints de STS y SSM los define la aplicación. No uses endpoints personalizados ni regiones de China.

## Ejemplo de política de lectura {#exemplo-de-politica-de-leitura}

El ejemplo usa una cuenta ficticia. Ajusta la región, la cuenta y el prefijo antes de asignar permisos. Empieza en un entorno de pruebas. Comprueba los permisos que ya concedan otras políticas.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

La acción [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) necesita `Resource: "*"`. Aunque la pantalla filtre los resultados, ese permiso permite consultar, fuera de la aplicación, metadatos de otros parámetros de la región. No pongas secretos en los nombres ni en las descripciones. Si los propios nombres necesitan aislamiento, separa las cuentas.

- Para consultar y restaurar versiones, añade `ssm:GetParameterHistory` al segundo bloque. Ese permiso también puede exponer la versión actual. Trátalo como acceso de lectura a secretos.
- Para crear, importar, actualizar o restaurar, añade `ssm:PutParameter` al segundo bloque. La verificación de escritura requiere lectura. Ningún flujo exige permiso de eliminación.
- La comparación y la ejecución usan `GetParameter` de forma individual. No hace falta conceder `GetParametersByPath` ni un acceso amplio a todas las rutas.
- Para parámetros protegidos con una clave KMS administrada por el cliente, comprueba también la política de esa clave. Limita los permisos a la clave correcta. La lectura requiere `kms:Decrypt`, la escritura Standard usa `kms:Encrypt` y la avanzada usa `kms:GenerateDataKey`. Consulta la [documentación de cifrado de Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Los parámetros nuevos usan el nivel Standard. Para exigir una clave propia en las escrituras, indica el ARN completo de la clave KMS al conectar el espacio, o usa `connect --kms-key-id ARN`. La clave debe pertenecer a la región y a la cuenta seleccionadas. Si falta el ARN, el valor predeterminado al crear es `alias/aws/ssm`. Las actualizaciones conservan la clave y el nivel existentes y se rechazan si el identificador no coincide con el ARN exigido. La opción no migra parámetros existentes ni restringe las lecturas por KMS. Aplica la restricción de lectura mediante IAM y la política de la clave. El límite de escritura de la aplicación es de 4096 bytes.

La aplicación no crea usuarios, no modifica políticas de IAM, no concede acceso entre cuentas ni aprovisiona claves KMS. Revisa las [orientaciones de acceso a Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) antes de habilitar la escritura.
