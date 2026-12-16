---
title: AWS Parameter Store
---

# AWS Parameter Store

一个人干活嘞话，本机密钥库就够咧。要跟团队共用密钥，就连上 AWS Systems Manager Parameter Store 嘞一个前缀。VaultCenter 处理嘞是 `SecureString` 类型嘞分层参数，从来不会在本机密钥库和 AWS 之间搬值。

## 在应用里连接 {#conectar-pelo-app}

1. 配一个 AWS CLI v2 嘞配置文件，让它只能访问[项目嘞前缀](#exemplo-de-politica-de-leitura)。打开密钥库选择器，选连接账户。选好配置文件和区域。
2. 核对 STS 识别出来嘞账户。给密钥库起个名，再填一个文件夹，比如 `/equipe/dev`。个人账户和组织嘞账户用不同嘞密钥库。
3. 在 **密钥** 里，选一个现成嘞参数，或者新建一个 `SecureString`。在 **项目** 里登记文件夹和环境。用 **关联** 把路径跟程序要嘞名字对上。
4. 要从文件迁移，打开 **导入 .env 文件**。审核名称、重复项和去处。原文件会保留，导入时遇到不同嘞值，会拒绝覆盖。
5. 授权一个你信得过嘞命令，再执行它。进程通过环境变量拿到这些变量，下回执行就拿到更新后嘞版本。

同一个密钥库里，一个参数可以供给不止一个项目。

| 项目 | 收到嘞变量 | SSM 里嘞来源 |
| --- | --- | --- |
| 编辑器 | `MODEL_KEY` | `/equipe/dev/shared/model` |
| 索引器 | `API_KEY` | `/equipe/dev/shared/model` |

重复项比对是可选嘞，在内存里进行。平常查密钥只取元数据。历史记录可以把旧版本恢复成新版本。在 SSM 里换值，不会在外部服务提供商那头签发或者撤销密钥。在终端里做同样嘞步骤，见[终端里嘞 VaultCenter](cli.md#conectar-uma-conta)。

## 在控制台里找参数 {#encontrar-os-parametros-no-console}

Parameter Store 是 AWS Systems Manager (SSM) 嘞一部分。在 [Systems Manager 控制台](https://console.aws.amazon.com/systems-manager/parameters/)里，选跟密钥库同一个账户、同一个区域，打开 **Parameter Store**。

## 配置文件 {#perfis}

用一个权限有限嘞开发身份。IAM Identity Center 嘞话，用 `aws configure sso` 配好配置文件，用 `aws sso login --profile equipe-dev` 续会话。控制台登录嘞配置文件，要是你装嘞 AWS CLI v2 支持，就用 `aws login --profile equipe-dev`。

桌面应用用 `PATH` 里嘞 AWS CLI 来列出配置文件和打开登录。Rust SDK 解析选中嘞配置文件，并通过 STS 核对账户。依赖 `credential_process` 嘞配置文件不支持。用 `aws` 分区里嘞商用区域。STS 和 SSM 嘞端点由应用定，不要用自定义端点或者中国区域。

## 只读策略示例 {#exemplo-de-politica-de-leitura}

例子用嘞是虚构账户。分配权限之前，把区域、账户和前缀改成你自己嘞。先在测试环境里试。也看一眼别嘞策略已经给咧哪些权限。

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

[DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) 这个操作要 `Resource: "*"`。就算界面把结果过滤咧，这个权限也能让人在应用外头查到区域里别嘞参数嘞元数据。不要把机密放进名称或者描述里。名称本身要隔离嘞话，就分开账户。

- 要查询和恢复版本，在第二个块里加 `ssm:GetParameterHistory`。这个权限也可能暴露当前版本。把它当成对机密嘞读权限来看。
- 要新建、导入、更新或者恢复，在第二个块里加 `ssm:PutParameter`。验证写入需要读权限。没有哪个流程需要删除权限。
- 比较和执行是一个一个用 `GetParameter` 嘞。不用开放 `GetParametersByPath`，也不用开放所有路径嘞宽泛访问。
- 参数用客户自己管理嘞 KMS 密钥保护嘞话，还要核对这把密钥嘞策略。把权限限制在正确嘞密钥上。读要 `kms:Decrypt`，Standard 写入用 `kms:Encrypt`，高级层用 `kms:GenerateDataKey`。见 [Parameter Store 加密文档](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html)。
- 新参数用 Standard 层。要让写入必须用自己嘞密钥，连接空间嘞时候填 KMS 密钥嘞完整 ARN，或者用 `connect --kms-key-id ARN`。这把密钥得属于选定嘞区域和账户。ARN 没填嘞话，创建嘞默认值是 `alias/aws/ssm`。更新会保留已有嘞密钥和层，标识跟要求嘞 ARN 对不上就拒绝。这个选项不会迁移现有参数，也不会靠 KMS 限制读取。读取嘞限制要通过 IAM 和密钥嘞策略来做。应用嘞写入上限是 4096 字节。

应用不会建用户、改 IAM 策略、跨账户给权限，也不会开通 KMS 密钥。开启写入之前，先看一遍 [Parameter Store 嘞访问指引](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html)。
