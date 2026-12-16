---
title: AWS Parameter Store
---

# AWS Parameter Store

The local vault is enough if you work alone. To share keys with a team, connect an AWS Systems Manager Parameter Store prefix. VaultCenter works with hierarchical parameters of type `SecureString` and never transfers values between the local vault and AWS.

## Connect from the app {#conectar-pelo-app}

1. Configure an AWS CLI v2 profile with [access limited to the project prefix](#exemplo-de-politica-de-leitura). Open the vault selector and choose to connect an account. Select the profile and the region.
2. Check the account that STS identified. Give the vault a name and enter a folder, for example `/equipe/dev`. Use different vaults for your personal account and your organization's account.
3. In **Keys**, choose an existing parameter or create a `SecureString`. In **Projects**, register the folder and the environment. Use **Link** to map the path to the name the program expects.
4. To migrate from a file, open **Import .env file**. Review the names, the duplicates and the destinations. The original file is preserved, and the import refuses to replace a different value.
5. Authorize a trusted command and run it. The process receives the variables in its environment and, on the next run, the updated versions.

A single parameter can serve more than one project in the same vault.

| Project | Variable received | Source in SSM |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indexer | `API_KEY` | `/equipe/dev/shared/model` |

Duplicate comparison is optional and happens in memory. The normal key listing retrieves only metadata. The history lets you restore an earlier version as a new version. Changing a value in SSM does not issue or revoke the key at the external provider. The same steps from the terminal are in [VaultCenter in the terminal](cli.md#conectar-uma-conta).

## Find the parameters in the console {#encontrar-os-parametros-no-console}

Parameter Store is part of AWS Systems Manager (SSM). In the [Systems Manager console](https://console.aws.amazon.com/systems-manager/parameters/), choose the same account and region as the vault and open **Parameter Store**.

## Profiles {#perfis}

Use a development identity with limited permissions. For IAM Identity Center, configure the profile with `aws configure sso` and renew the session with `aws sso login --profile equipe-dev`. Console sign-in profiles use `aws login --profile equipe-dev` when your AWS CLI v2 installation supports it.

The desktop app uses the AWS CLI on the `PATH` to list profiles and open sign-in. The Rust SDK resolves the selected profile and checks the account through STS. Profiles that rely on `credential_process` are not supported. Use commercial regions in the `aws` partition. The STS and SSM endpoints are set by the app. Do not use custom endpoints or China regions.

## Example read policy {#exemplo-de-politica-de-leitura}

The example uses a fictitious account. Adjust the region, account and prefix before assigning permissions. Start in a test environment. Check the permissions already granted by other policies.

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

The [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) action requires `Resource: "*"`. Even if the screen filters the results, this permission lets anyone holding it query the metadata of other parameters in the region outside the app. Do not put secrets in names or descriptions. If the names themselves need isolation, use separate accounts.

- To view and restore versions, add `ssm:GetParameterHistory` to the second block. This permission can also expose the current version. Treat it as read access to secrets.
- To create, import, update or restore, add `ssm:PutParameter` to the second block. Write verification requires read access. No flow requires delete permission.
- Comparison and execution call `GetParameter` one parameter at a time. You do not need to allow `GetParametersByPath` or broad access to every path.
- For parameters protected with a customer managed KMS key, also check that key's policy. Limit the permissions to the correct key. Reading requires `kms:Decrypt`, Standard writes use `kms:Encrypt` and Advanced writes use `kms:GenerateDataKey`. See the [Parameter Store encryption documentation](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- New parameters use the Standard tier. To require your own key for writes, enter the full ARN of the KMS key when you connect the workspace, or use `connect --kms-key-id ARN`. The key must belong to the selected region and account. If no ARN is set, the default for new parameters is `alias/aws/ssm`. Updates keep the existing key and tier, and are refused if the identifier does not match the required ARN. The option does not migrate existing parameters or restrict reads through KMS. Enforce read restrictions with IAM and the key policy. The app's write limit is 4096 bytes.

The app does not create users, change IAM policies, grant cross-account access or provision KMS keys. Review the [Parameter Store access guidance](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) before enabling writes.
