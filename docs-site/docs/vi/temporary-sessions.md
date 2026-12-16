---
title: Phiên AWS tạm thời
---

# Phiên AWS tạm thời cho một tác vụ cục bộ

`vaultcenter-session` trao thông tin đăng nhập tạm thời cho một chương trình do chủ sở hữu kho khóa chọn. Nó dùng hồ sơ, tài khoản và vùng của một [không gian làm việc AWS đã kết nối](aws.md). Nó hoạt động qua terminal, không có công cụ chạy trong MCP và không tạo khóa trong kho khóa, trong SSM hay trong tập tin `.env`.

## Khi nào dùng {#quando-usar}

Dùng cho một tác vụ ngắn mà kết quả có thể được kiểm chứng qua mã thoát hoặc hiệu quả mong đợi trên dịch vụ. Chương trình chạy trong thư mục hiện tại, không có đầu vào chuẩn, đầu ra chuẩn hay đầu ra lỗi. VaultCenter báo mã thoát. Đừng dùng với các dịch vụ cần chạy liên tục hoặc mở một terminal tương tác.

Biên dịch bằng `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Các ví dụ dùng tên giả. Hãy thay không gian làm việc, vai trò và đường dẫn bằng chương trình đã cài.

### Đảm nhận một vai trò trong 15 phút {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Vai trò phải tồn tại trong tài khoản của không gian làm việc và cho phép chủ thể của hồ sơ đảm nhận nó. Hãy chọn một vai trò có quyền tối thiểu cho tác vụ. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) cấp một phiên mới sau khi phê duyệt. Với lệnh này, mặc định là 15 phút và giới hạn là 60. Một thông tin đăng nhập vĩnh viễn của hồ sơ có thể ký yêu cầu gửi tới STS, nhưng không bao giờ được trao cho chương trình. Không có việc tạo vai trò hay thay đổi chính sách IAM.

### Dùng lại thời gian còn lại của phiên hồ sơ {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Khi không có `--role-arn`, hồ sơ phải cung cấp một thông tin đăng nhập tạm thời có token, thời điểm hết hạn xác định và thời gian hiệu lực còn lại từ 30 giây đến 60 phút. Nếu phiên SSO kéo dài hơn, hãy dùng một vai trò có thời hạn ngắn hơn. Lệnh không mở trình duyệt, không làm mới phiên đăng nhập tương tác và không chấp nhận thông tin đăng nhập vĩnh viễn thay thế.

## Cần kiểm tra gì trước khi phê duyệt {#o-que-conferir-antes-de-aprovar}

1. Xem lại tài khoản, hồ sơ, vùng, vai trò hoặc chế độ phiên, thư mục, tệp thực thi, SHA-256 và các đối số. Đừng đặt bí mật vào các đối số. Chúng xuất hiện trong phần xem xét và có thể được lưu trong lịch sử của terminal.
2. Gõ `EXECUTAR` và mật khẩu cục bộ của VaultCenter. Phần xem xét hết hạn sau năm phút và chỉ dùng được một lần. Chương trình được kiểm tra lại trước khi bắt đầu. Một lần chạy mới đòi hỏi một ủy quyền khác.
3. Kiểm tra mã thoát. Sự kiện `awsSession` ghi lại không gian làm việc, vùng, thời gian và kết quả sau lần thử, không kèm đối số hay giá trị thông tin đăng nhập.

Máy khách gọi [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) để xác nhận tài khoản của nguồn. Khi có vai trò, nó cũng kiểm tra danh tính của phiên mới bằng thông tin đăng nhập vừa cấp. Tài khoản khác, vai trò sai lệch, thiếu token, khóa vĩnh viễn, thời điểm hết hạn không xác định hoặc thời lượng ngoài khoảng cho phép đều làm dừng thao tác.

Chương trình nhận `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` và `AWS_DEFAULT_REGION` trong một môi trường sạch. Việc truy vấn siêu dữ liệu EC2 và việc ghi đè endpoint bằng cấu hình đều bị tắt. Hồ sơ nguồn và các khóa khác của kho khóa không được đưa vào. Trình khởi chạy giới hạn thời gian chờ trong thời hạn còn lại của phiên và cố gắng kết thúc tác vụ khi đạt giới hạn đó. Thời hạn hiệu lực thực sự do AWS áp dụng.

**Chương trình và các tiến trình con cháu của nó có thể dùng hoặc sao chép thông tin đăng nhập.** Chỉ chạy mã đáng tin cậy. Việc xem xét tệp thực thi không kiểm tra các phần phụ thuộc, các script truyền làm đối số hay các truy cập do chính chương trình thực hiện. Tiền tố SSM của không gian làm việc giới hạn các thao tác của VaultCenter, không giới hạn quyền của phiên trong IAM. Kết thúc tác vụ không thu hồi phiên trên AWS. Thông tin đăng nhập có thể vẫn còn hiệu lực cho đến khi hết hạn.

## Amazon Bedrock {#amazon-bedrock}

Một chương trình dùng SDK của AWS với xác thực SigV4 có thể dùng phiên ở trên, miễn là vai trò cho phép thao tác và mô hình. Một máy khách đòi `AWS_BEARER_TOKEN_BEDROCK` cần một định dạng khác. AWS cung cấp một [bộ tạo token ngắn hạn chính thức cho Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) cho Python, JavaScript và Java. Một bên sử dụng tương thích có thể gọi bộ tạo này trong bộ nhớ từ phiên tạm thời. Token thừa hưởng quyền của chủ thể và hết hạn tối đa cùng lúc với phiên gốc. VaultCenter không chuyển đổi khóa Bedrock vĩnh viễn và không ghi token đã tạo.
