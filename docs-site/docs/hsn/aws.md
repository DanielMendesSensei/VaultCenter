---
title: AWS Parameter Store
---

# AWS Parameter Store

一个人干活，本地密钥库就够哒。要跟团队共用密钥，就连上 AWS Systems Manager Parameter Store 个一个前缀。VaultCenter 处理个是层级式个 `SecureString` 参数，从来不在本地密钥库跟 AWS 之间搬值。

## 在应用里连接 {#conectar-pelo-app}

1. 配一个 AWS CLI v2 个配置文件，[只能访问项目个前缀](#exemplo-de-politica-de-leitura)。打开密钥库选择器，选连接账户。选好配置文件跟区域。
2. 核对 STS 认出来个账户。给密钥库取个名字，再填一个文件夹，比如 `/equipe/dev`。个人账户跟组织账户用不同个密钥库。
3. 在 **密钥** 里选一个已有个参数，或者新建一个 `SecureString`。在 **项目** 里登记文件夹跟环境。用 **关联** 把路径跟程序要个名字对起来。
4. 要从文件迁过来，打开 **导入 .env 文件**。审核名称、重复项跟目标。原文件保留，导入也不会覆盖不同个值。
5. 授权一条可信个命令，运行它。进程通过环境拿到变量，下次运行拿到更新后个版本。

一个参数可以供同一个密钥库里个多个项目用。

| 项目 | 收到个变量 | SSM 里个来源 |
| --- | --- | --- |
| 编辑器 | `MODEL_KEY` | `/equipe/dev/shared/model` |
| 索引器 | `API_KEY` | `/equipe/dev/shared/model` |

重复项比较是可选个，在内存里做。平常查密钥只取元数据。历史记录可以把以前个版本恢复成新版本。在 SSM 里换值，不会在外部服务商那边签发或者撤销密钥。在终端里做同样个步骤，见[终端里个 VaultCenter](cli.md#conectar-uma-conta)。

## 在控制台里找参数 {#encontrar-os-parametros-no-console}

Parameter Store 是 AWS Systems Manager（SSM）个一部分。在 [Systems Manager 控制台](https://console.aws.amazon.com/systems-manager/parameters/)里，选跟密钥库一样个账户跟区域，打开 **Parameter Store**。

## 配置文件 {#perfis}

用权限受限个开发身份。用 IAM Identity Center 个话，用 `aws configure sso` 配好配置文件，再用 `aws sso login --profile equipe-dev` 续期会话。通过控制台登录个配置文件，要是你装个 AWS CLI v2 支持，就用 `aws login --profile equipe-dev`。

桌面应用用 `PATH` 里个 AWS CLI 来列配置文件、打开登录。Rust SDK 解析选中个配置文件，通过 STS 核对账户。依赖 `credential_process` 个配置文件不支持。用 `aws` 分区里个商业区域。STS 跟 SSM 个端点由应用定。莫用自定义端点，也莫用中国区域。

## 读取策略个例子 {#exemplo-de-politica-de-leitura}

例子用个是虚构账户。分配权限之前，先调整区域、账户跟前缀。先在测试环境里试。核对别个策略是不是已经给过权限。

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

动作 [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) 要 `Resource: "*"`。界面就算把结果过滤哒，这个权限还是让人在应用外头能查到区域里别个参数个元数据。莫把机密放进名称或者描述里。要是名称本身也要隔离，就分开账户。

- 要查询跟恢复版本，给第二个块加上 `ssm:GetParameterHistory`。这个权限也可能暴露当前版本。把它当成对机密个读取权限。
- 要新建、导入、更新或者恢复，给第二个块加上 `ssm:PutParameter`。写入校验要有读权限。没得哪个流程要删除权限。
- 比较跟运行都是一个一个用 `GetParameter`。不用放开 `GetParametersByPath`，也不用放开对所有路径个宽泛访问。
- 要是参数用客户管理个 KMS 密钥保护，也要核对那个密钥个策略。把权限限制在正确个密钥上。读取要 `kms:Decrypt`，Standard 写入用 `kms:Encrypt`，Advanced 用 `kms:GenerateDataKey`。见 [Parameter Store 加密文档](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html)。
- 新参数用 Standard 层。要让写入一定用自己个密钥，连接空间个时候填 KMS 密钥个完整 ARN，或者用 `connect --kms-key-id ARN`。密钥必须属于选中个区域跟账户。没填 ARN 个话，新建时个默认值是 `alias/aws/ssm`。更新会保留已有个密钥跟层，要是标识跟要求个 ARN 对不上，就会被拒绝。这个选项不会迁移已有个参数，也不会靠 KMS 限制读取。读取个限制要靠 IAM 跟密钥策略。应用个写入上限是 4096 字节。

应用不会新建用户、改 IAM 策略、给跨账户授权，也不会开通 KMS 密钥。启用写入之前，先看一遍 [Parameter Store 个访问指引](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html)。
