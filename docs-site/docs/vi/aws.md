---
title: AWS Parameter Store
---

# AWS Parameter Store

Kho khóa cục bộ là đủ cho người làm việc một mình. Để chia sẻ khóa với một nhóm, hãy kết nối một tiền tố của AWS Systems Manager Parameter Store. VaultCenter làm việc với các tham số phân cấp kiểu `SecureString` và không bao giờ chuyển giá trị giữa kho khóa cục bộ và AWS.

## Kết nối qua ứng dụng {#conectar-pelo-app}

1. Cấu hình một hồ sơ AWS CLI v2 với [quyền truy cập giới hạn trong tiền tố của dự án](#exemplo-de-politica-de-leitura). Mở bộ chọn kho khóa và chọn kết nối một tài khoản. Chọn hồ sơ và vùng.
2. Kiểm tra tài khoản mà STS đã nhận diện. Đặt tên cho kho khóa và nhập một thư mục, chẳng hạn `/equipe/dev`. Dùng các kho khóa khác nhau cho tài khoản cá nhân và tài khoản của tổ chức.
3. Trong **Khóa**, chọn một tham số có sẵn hoặc tạo một `SecureString`. Trong **Dự án**, đăng ký thư mục và môi trường. Dùng **Liên kết** để gắn đường dẫn với tên mà chương trình mong đợi.
4. Để chuyển từ một tập tin, mở **Nhập tập tin .env**. Xem lại các tên, các mục trùng và các đích đến. Tập tin gốc được giữ nguyên, và việc nhập từ chối ghi đè một giá trị khác.
5. Cho phép một lệnh đáng tin cậy và chạy nó. Tiến trình nhận các biến trong môi trường và, ở lần chạy tiếp theo, nhận các phiên bản đã cập nhật.

Một tham số duy nhất có thể phục vụ nhiều dự án trong cùng một kho khóa.

| Dự án | Biến nhận được | Nguồn trong SSM |
| --- | --- | --- |
| Trình soạn thảo | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Trình lập chỉ mục | `API_KEY` | `/equipe/dev/shared/model` |

Việc so sánh các mục trùng là tùy chọn và diễn ra trong bộ nhớ. Lần tra cứu khóa thông thường chỉ lấy siêu dữ liệu. Lịch sử cho phép khôi phục một phiên bản trước thành phiên bản mới. Đổi giá trị trong SSM không cấp phát hay thu hồi khóa ở nhà cung cấp bên ngoài. Các bước tương tự trong terminal nằm ở [VaultCenter trong terminal](cli.md#conectar-uma-conta).

## Tìm các tham số trong console {#encontrar-os-parametros-no-console}

Parameter Store là một phần của AWS Systems Manager (SSM). Trong [console của Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/), chọn cùng tài khoản và cùng vùng với kho khóa rồi mở **Parameter Store**.

## Hồ sơ {#perfis}

Hãy dùng một danh tính phát triển với quyền hạn giới hạn. Với IAM Identity Center, cấu hình hồ sơ bằng `aws configure sso` và làm mới phiên bằng `aws sso login --profile equipe-dev`. Các hồ sơ đăng nhập qua console dùng `aws login --profile equipe-dev` khi tương thích với bản cài AWS CLI v2.

Ứng dụng máy tính dùng AWS CLI trong `PATH` để liệt kê hồ sơ và mở phần đăng nhập. SDK Rust xử lý hồ sơ đã chọn và kiểm tra tài khoản qua STS. Các hồ sơ phụ thuộc vào `credential_process` không được hỗ trợ. Hãy dùng các vùng thương mại của phân vùng `aws`. Các endpoint của STS và SSM do ứng dụng quy định. Đừng dùng endpoint tùy chỉnh hay các vùng của Trung Quốc.

## Ví dụ chính sách đọc {#exemplo-de-politica-de-leitura}

Ví dụ dùng một tài khoản giả. Hãy điều chỉnh vùng, tài khoản và tiền tố trước khi gán quyền. Bắt đầu ở môi trường thử nghiệm. Kiểm tra các quyền đã được cấp bởi những chính sách khác.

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

Hành động [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) cần `Resource: "*"`. Dù màn hình có lọc kết quả, quyền này cho phép tra cứu siêu dữ liệu của các tham số khác trong vùng bên ngoài ứng dụng. Đừng đặt bí mật vào tên hay mô tả. Nếu chính các tên cần được cách ly, hãy tách thành các tài khoản riêng.

- Để tra cứu và khôi phục các phiên bản, hãy thêm `ssm:GetParameterHistory` vào khối thứ hai. Quyền này cũng có thể làm lộ phiên bản hiện tại. Hãy coi nó như quyền đọc bí mật.
- Để tạo, nhập, cập nhật hoặc khôi phục, hãy thêm `ssm:PutParameter` vào khối thứ hai. Việc kiểm tra ghi đòi hỏi quyền đọc. Không quy trình nào cần quyền xóa.
- Việc so sánh và chạy dùng `GetParameter` từng cái một. Không cần cấp `GetParametersByPath`, cũng không cần quyền rộng cho mọi đường dẫn.
- Với các tham số được bảo vệ bằng khóa KMS do khách hàng quản lý, hãy kiểm tra thêm chính sách của khóa đó. Giới hạn quyền ở đúng khóa. Việc đọc cần `kms:Decrypt`, việc ghi ở tầng Standard dùng `kms:Encrypt` và tầng nâng cao dùng `kms:GenerateDataKey`. Xem [tài liệu mã hóa của Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Tham số mới dùng tầng Standard. Để bắt buộc dùng khóa riêng khi ghi, hãy nhập ARN đầy đủ của khóa KMS khi kết nối không gian làm việc, hoặc dùng `connect --kms-key-id ARN`. Khóa phải thuộc về vùng và tài khoản đã chọn. Nếu thiếu ARN, mặc định khi tạo là `alias/aws/ssm`. Các lần cập nhật giữ nguyên khóa và tầng hiện có, và bị từ chối nếu định danh khác với ARN bắt buộc. Tùy chọn này không di chuyển các tham số hiện có và không hạn chế việc đọc qua KMS. Hãy áp dụng giới hạn đọc bằng IAM và chính sách của khóa. Giới hạn ghi của ứng dụng là 4096 byte.

Ứng dụng không tạo người dùng, không thay đổi chính sách IAM, không cấp quyền truy cập giữa các tài khoản và không cấp phát khóa KMS. Hãy xem lại [hướng dẫn truy cập Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) trước khi bật quyền ghi.
