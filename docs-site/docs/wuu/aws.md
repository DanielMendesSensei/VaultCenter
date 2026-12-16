---
title: AWS Parameter Store
---

# AWS Parameter Store

一个人干活，本机密钥库就够了。要搭团队共享密钥，就连一个 AWS Systems Manager Parameter Store 个前缀。VaultCenter 用个是分层个 `SecureString` 类型参数，勿会拿值勒本机密钥库搭 AWS 之间搬来搬去。

## 通过应用连接 {#conectar-pelo-app}

1. 勒 AWS CLI v2 里配置一个配置文件，[访问范围限制勒项目个前缀](#exemplo-de-politica-de-leitura)。打开密钥库选择器，选连接账户。选配置文件搭区域。
2. 核对 STS 识别出来个账户。给密钥库起个名字，再填一个文件夹，比如 `/equipe/dev`。个人账户搭组织个账户，用勿同个密钥库。
3. 勒 **密钥** 里，选一个已有个参数，或者创建一个 `SecureString`。勒 **项目** 里，登记文件夹搭环境。用 **关联** 拿路径搭程序要个名字连起来。
4. 要从文件迁移，打开 **导入 .env 文件**。检查名字、重复项搭目标。原来个文件勿会动，要是已经有勿同个值，导入会拒绝覆盖。
5. 授权一条可信个命令，再执行。进程勒环境里收到变量，下趟执行个辰光，收到个就是更新过个版本。

同一个密钥库里，一个参数好以供多个项目用。

| 项目 | 收到个变量 | SSM 里个来源 |
| --- | --- | --- |
| 编辑器 | `MODEL_KEY` | `/equipe/dev/shared/model` |
| 索引器 | `API_KEY` | `/equipe/dev/shared/model` |

重复项比较是可选个，勒内存里进行。普通个密钥查询只取元数据。历史记录好以拿之前个版本恢复成新版本。勒 SSM 里换值，勿会勒外部服务商搿面签发或者撤销密钥。勒终端里个同样步骤，见 [终端里个 VaultCenter](cli.md#conectar-uma-conta)。

## 勒控制台里找参数 {#encontrar-os-parametros-no-console}

Parameter Store 是 AWS Systems Manager (SSM) 个一部分。勒 [Systems Manager 控制台](https://console.aws.amazon.com/systems-manager/parameters/) 里，选搭密钥库相同个账户搭区域，打开 **Parameter Store**。

## 配置文件 {#perfis}

用权限有限个开发身份。用 IAM Identity Center 个话，用 `aws configure sso` 配置配置文件，再用 `aws sso login --profile equipe-dev` 续会话。要是和侬安装个 AWS CLI v2 兼容，控制台登录类个配置文件用 `aws login --profile equipe-dev`。

桌面应用用 `PATH` 里个 AWS CLI 列举配置文件、打开登录。Rust SDK 解析选中个配置文件，并且通过 STS 核对账户。依赖 `credential_process` 个配置文件勿支持。用 `aws` 分区个商业区域。STS 搭 SSM 个端点由应用决定。勿要用自定义端点或者中国区域。

## 只读策略个例子 {#exemplo-de-politica-de-leitura}

例子用个是虚构个账户。分配权限之前，先调整区域、账户搭前缀。先勒测试环境里开始。核对其他策略已经授予个权限。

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

操作 [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) 需要 `Resource: "*"`。就算界面会过滤结果，搿个权限也允许勒应用外头查询搿个区域里别个参数个元数据。勿要拿秘密放进名字或者描述里。要是名字本身就要隔离，就分开账户。

- 要查询搭恢复版本，勒第二段里加 `ssm:GetParameterHistory`。搿个权限也可能暴露当前个版本。要当成读取秘密个权限来对待。
- 要创建、导入、更新或者恢复，勒第二段里加 `ssm:PutParameter`。检查写入需要读权限。呒没一个流程需要删除权限。
- 比较搭执行逐个用 `GetParameter`。勿需要开放 `GetParametersByPath`，也勿需要开放所有路径个宽泛访问。
- 参数用客户管理个 KMS 密钥保护个话，还要核对搿把密钥个策略。拿权限限制勒正确个密钥浪。读取需要 `kms:Decrypt`，Standard 个写入用 `kms:Encrypt`，Advanced 用 `kms:GenerateDataKey`。见 [Parameter Store 加密文档](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html)。
- 新参数用 Standard 层级。要让写入强制用专用密钥，连接空间个辰光填 KMS 密钥个完整 ARN，或者用 `connect --kms-key-id ARN`。搿把密钥要属于选中个区域搭账户。要是呒没 ARN，创建个默认值是 `alias/aws/ssm`。更新会保留已有个密钥搭层级；要是标识符搭要求个 ARN 勿一致，更新就被拒绝。搿个选项勿会迁移已有个参数，也勿会通过 KMS 限制读取。读取个限制要通过 IAM 搭密钥策略来做。应用个写入上限是 4096 字节。

应用勿创建用户、勿修改 IAM 策略、勿授予跨账户访问，也勿预置 KMS 密钥。启用写入之前，先看 [Parameter Store 个访问指南](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html)。
