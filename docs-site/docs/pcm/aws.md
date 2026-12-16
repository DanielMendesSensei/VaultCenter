---
title: AWS Parameter Store
---

# AWS Parameter Store

Di local vault dey enough for person wey dey work alone. To share keys with team, connect one AWS Systems Manager Parameter Store prefix. VaultCenter dey work with hierarchical parameters of di type `SecureString` and e no dey ever move values between di local vault and AWS.

## Connect through di app {#conectar-pelo-app}

1. Set up AWS CLI v2 profile with [limited access to di prefix of di project](#exemplo-de-politica-de-leitura). Open di vault picker and choose to connect account. Choose di profile and di region.
2. Check di account wey STS identify. Give di vault name and enter one folder, for example `/equipe/dev`. Use different vaults for di personal account and di account of di organisation.
3. For **Keys**, choose parameter wey already dey or create one `SecureString`. For **Projects**, register di folder and di environment. Use **Link am** to connect di path to di name wey di program expect.
4. To move from file, open **Import di .env file**. Check di names, di duplicates and di destinations. Di original file go remain safe, and di import dey refuse to replace different value.
5. Approve command wey you trust and run am. Di process go receive di variables inside im environment and, for di next run, di updated versions.

One single parameter fit serve more than one project inside di same vault.

| Project | Variable wey e receive | Origin for SSM |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indexer | `API_KEY` | `/equipe/dev/shared/model` |

Di comparison of duplicates na optional and e dey happen inside memory. Di normal query of keys dey bring only metadata. Di history dey allow you restore earlier version as new version. If you change di value for SSM, e no dey create or cancel di key for di external provider. Di same steps for terminal dey for [VaultCenter for terminal](cli.md#conectar-uma-conta).

## Find di parameters for di console {#encontrar-os-parametros-no-console}

Parameter Store na part of AWS Systems Manager (SSM). For di [Systems Manager console](https://console.aws.amazon.com/systems-manager/parameters/), choose di same account and di same region of di vault and open **Parameter Store**.

## Profiles {#perfis}

Use development identity wey get limited permissions. For IAM Identity Center, set up di profile with `aws configure sso` and renew di session with `aws sso login --profile equipe-dev`. Profiles wey dey login through di console dey use `aws login --profile equipe-dev` wen dem match di installation of AWS CLI v2.

Di desktop app dey use di AWS CLI wey dey inside `PATH` to list profiles and open di login. Di Rust SDK dey resolve di profile wey you choose and e dey check di account through STS. Profiles wey depend on `credential_process` no dey supported. Use commercial regions of di `aws` partition. Di application dey define di STS and SSM endpoints. No use custom endpoints or regions of China.

## Example of read policy {#exemplo-de-politica-de-leitura}

Di example dey use sample account. Adjust region, account and prefix before you assign permissions. Start for test environment. Check permissions wey other policies don already give.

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

Di action [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) need `Resource: "*"`. Even if di screen dey filter di results, dis permission dey allow person to check metadata of other parameters of di region outside di application. No put secrets inside names or descriptions. If di names themselves need isolation, separate di accounts.

- To check and restore versions, add `ssm:GetParameterHistory` to di second block. Dis permission fit also expose di current version. Treat am as read access to secrets.
- To create, import, update or restore, add `ssm:PutParameter` to di second block. Di verification of di write need read. No flow need permission to delete.
- Di comparison and di run dey use `GetParameter` one by one. You no need to allow `GetParametersByPath`, or wide access to all paths.
- For parameters wey customer-managed KMS key dey protect, check di policy of dat key too. Limit di permissions to di correct key. Reading need `kms:Decrypt`, Standard write dey use `kms:Encrypt` and advanced write dey use `kms:GenerateDataKey`. See di [documentation about Parameter Store encryption](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- New parameters dey use di Standard tier. To force your own key for writes, enter di full ARN of di KMS key wen you dey connect di workspace, or use `connect --kms-key-id ARN`. Di key must belong to di region and account wey you choose. If di ARN no dey, di default for creation na `alias/aws/ssm`. Updates dey keep di key and di tier wey already dey and dem go refuse am if di identifier no match di ARN wey dem need. Dis option no dey move parameters wey already dey and e no dey restrict reads by KMS. Apply di restriction for reading through IAM and di policy of di key. Di write limit of di application na 4096 bytes.

Di application no dey create users, change IAM policies, give access between accounts or provision KMS keys. Check di [guidance about access to Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) before you enable writing.
