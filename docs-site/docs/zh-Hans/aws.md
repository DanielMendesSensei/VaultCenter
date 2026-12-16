---
title: AWS Parameter Store
---

# AWS Parameter Store

独自工作的人，本地密钥库就够了。要与团队共享密钥，请连接一个 AWS Systems Manager Parameter Store 前缀。VaultCenter 使用类型为 `SecureString` 的层级参数，并且从不在本地密钥库与 AWS 之间转移值。

## 通过应用连接 {#conectar-pelo-app}

1. 配置一个 AWS CLI v2 配置文件，并让它[只能访问项目前缀](#exemplo-de-politica-de-leitura)。打开密钥库选择器，选择连接账户。选择配置文件和区域。
2. 核对 STS 识别出的账户。为密钥库命名，并填写一个文件夹，例如 `/equipe/dev`。个人账户和组织账户请使用不同的密钥库。
3. 在 **密钥** 中选择一个已有参数，或创建一个 `SecureString`。在 **项目** 中登记文件夹和环境。使用 **关联** 把路径与程序期望的名称对应起来。
4. 要从文件迁移，请打开 **导入 .env 文件**。检查名称、重复项和目标。原文件保持不变，而且导入会拒绝覆盖不同的值。
5. 授权一个可信命令并运行。进程通过环境变量接收这些变量，下次运行时则拿到更新后的版本。

同一个参数可以供同一密钥库中的多个项目使用。

| 项目 | 收到的变量 | SSM 中的来源 |
| --- | --- | --- |
| 编辑器 | `MODEL_KEY` | `/equipe/dev/shared/model` |
| 索引器 | `API_KEY` | `/equipe/dev/shared/model` |

重复项比较是可选的，并且在内存中进行。普通的密钥查询只获取元数据。通过历史记录，可以把之前的版本恢复为新版本。在 SSM 中更换值，不会在外部提供方签发或撤销密钥。在终端中的相同步骤见[在终端使用 VaultCenter](cli.md#conectar-uma-conta)。

## 在控制台中找到参数 {#encontrar-os-parametros-no-console}

Parameter Store 属于 AWS Systems Manager（SSM）。在 [Systems Manager 控制台](https://console.aws.amazon.com/systems-manager/parameters/)中，选择与密钥库相同的账户和区域，然后打开 **Parameter Store**。

## 配置文件 {#perfis}

请使用权限受限的开发身份。对于 IAM Identity Center，用 `aws configure sso` 配置文件，并用 `aws sso login --profile equipe-dev` 续期会话。通过控制台登录的配置文件，在与你的 AWS CLI v2 安装兼容时，使用 `aws login --profile equipe-dev`。

桌面版使用 `PATH` 中的 AWS CLI 来枚举配置文件并打开登录页面。Rust SDK 解析所选的配置文件，并通过 STS 核对账户。依赖 `credential_process` 的配置文件不受支持。请使用 `aws` 分区的商业区域。STS 和 SSM 的端点由应用确定。不要使用自定义端点或中国区域。

## 读取策略示例 {#exemplo-de-politica-de-leitura}

示例使用的是虚构账户。分配权限之前，请调整区域、账户和前缀。先从测试环境开始，并检查其他策略已授予的权限。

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

操作 [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) 需要 `Resource: "*"`。即使界面会筛选结果，这项权限也允许在应用之外查询该区域中其他参数的元数据。不要把密钥放进名称或描述中。如果名称本身也需要隔离，请使用不同的账户。

- 要查询和恢复版本，请在第二个语句块中加入 `ssm:GetParameterHistory`。这项权限也可能暴露当前版本，请把它当作对密钥的读取权限。
- 要创建、导入、更新或恢复，请在第二个语句块中加入 `ssm:PutParameter`。写入验证需要读取权限。没有任何流程需要删除权限。
- 比较和执行都是逐个使用 `GetParameter`。无需开放 `GetParametersByPath`，也无需对所有路径开放宽泛的访问。
- 对于用客户托管的 KMS 密钥保护的参数，请同时检查该密钥的策略，并把权限限制在正确的密钥上。读取需要 `kms:Decrypt`，Standard 写入使用 `kms:Encrypt`，Advanced 使用 `kms:GenerateDataKey`。请参阅 [Parameter Store 加密文档](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html)。
- 新参数使用 Standard 层级。要在写入时强制使用自己的密钥，请在连接工作区时填写 KMS 密钥的完整 ARN，或使用 `connect --kms-key-id ARN`。该密钥必须属于所选的区域和账户。如果没有 ARN，创建时的默认值是 `alias/aws/ssm`。更新会保留现有的密钥和层级，如果标识符与要求的 ARN 不一致则会被拒绝。该选项不会迁移现有参数，也不会通过 KMS 限制读取。请通过 IAM 和密钥策略来应用读取限制。应用的写入上限是 4096 字节。

应用不会创建用户、修改 IAM 策略、授予跨账户访问，也不会配置 KMS 密钥。启用写入之前，请查阅 [Parameter Store 访问指南](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html)。
