---
title: Sao lưu lên S3
---

# Sao lưu di động lên S3 trên Linux

Dịch vụ theo dõi kho khóa cục bộ trong lúc người dùng còn đăng nhập. Sau một lần ghi vào SQLite, nó chờ hai giây, so sánh trạng thái với lần gửi đã được xác nhận gần nhất và tạo một bản sao khi có thay đổi. Việc kiểm tra cũng chạy sau khi đăng nhập và khoảng mỗi năm phút. Các thay đổi nhanh có thể chỉ tạo một bản sao chứa nhiều phiên bản của các khóa.

Tập tin vẫn giữ định dạng `VCBACK01`. Hãy dùng cùng cụm từ khôi phục của bản sao mà bạn đã chọn khi kích hoạt chuỗi sao lưu. Để khôi phục, tải phiên bản mong muốn và mở **Khôi phục bản sao lưu** trong một kho khóa trống. Bản sao chứa các tham chiếu, giá trị và lịch sử phiên bản. Các tệp kê khai dự án và quyền chạy được lưu riêng. Dịch vụ không sao chép cơ sở dữ liệu SQLite, dữ liệu xác thực hay các mục của vòng chìa khóa lên AWS.

## Cài đặt lần đầu {#primeira-instalacao}

Cấu hình này là tùy chọn. Trình cài đặt không tạo tài khoản, bucket hay người dùng IAM. Nó dùng kho khóa cục bộ mặc định trong một phiên đồ họa Linux có systemd của người dùng và Secret Service đã mở khóa. Nếu máy đã có dịch vụ, hãy xem trạng thái của nó ở mục [Vận hành](#operacao-no-computador-configurado). Đừng cài đặt lại đè lên cấu hình hiện có.

1. Trong VaultCenter, tạo một bản sao di động mới nhất và kiểm tra việc khôi phục trong một kho khóa trống. Cất cụm từ riêng. Cho đến khi cấu hình xong, hãy tránh sửa các khóa.
2. Trong tài khoản AWS đích, chuẩn bị một bucket S3 riêng tư đa dụng, tắt ACL, bật mọi chế độ chặn truy cập công khai, dùng SSE-S3 và [bật quản lý phiên bản](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Chờ 15 phút sau khi bật quản lý phiên bản lần đầu. Dùng một tên không có dấu chấm. Đối tượng `portable/VaultCenter.vcbackup` phải còn trống. Dùng một bucket khác cho mỗi kho khóa.
3. Tạo một người dùng IAM chuyên dùng để gửi, không có đường dẫn tùy chỉnh, không có đăng nhập console, nhóm hay quyền nào khác. Thay `meu-bucket-de-backup` bên dưới bằng tên bạn đã chọn và gán chính sách cho người dùng. Tạo một khóa truy cập riêng và chuẩn bị nhập nó vào terminal. Đừng dùng thông tin đăng nhập quản trị.

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. Kiểm tra bạn có Python 3.11 trở lên, `/usr/bin/secret-tool`, `/usr/bin/systemctl` và AWS CLI v2 tại `~/.local/bin/aws`. Nếu bạn đã dùng AWS CLI v2 ở đường dẫn khác, hãy tạo một liên kết tới tệp thực thi đó ở vị trí mong đợi. Dùng cùng tài khoản Linux sở hữu kho khóa, không dùng `sudo`.
5. Với RPM hoặc DEB đã cài, vào `/usr/lib/vaultcenter`. Với gói đầy đủ `.tar.gz`, vào thư mục đã giải nén có chứa `bin/` và `scripts/`. Chạy lệnh dưới đây trong Bash. Bốn trường đầu xác định đích đến. Không trường nào là ID của khóa truy cập.

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

Kiểm tra đích đến, gõ `ATIVAR` và nhập mật khẩu cục bộ cùng cụm từ của bản sao vào các ô được ẩn. Sau đó, nhập ID và khóa bí mật truy cập IAM vào hai ô được ẩn của trình cài đặt. Đừng bao giờ đặt các giá trị này trên dòng lệnh. Lần gửi đầu tiên dùng chính bản sao đã được kiểm tra. Bộ giám sát chỉ được kích hoạt sau khi S3 xác nhận đã ghi.

Nếu trình cài đặt cho biết có thể tiếp tục, hãy lặp lại lệnh với các tham số giống hệt và thêm `--resume` trong cùng bản phân phối. Nếu đối tượng đã tồn tại mà không có biên nhận cục bộ, hãy kiểm tra phiên bản và tập tin trên AWS trước bất kỳ lần thử mới nào. Lần gửi đầu tiên không bao giờ thay thế một đối tượng có sẵn.

## Ủy quyền và giới hạn {#autorizacao-e-limites}

- Việc ủy quyền diễn ra cục bộ và độc lập với MCP. Lệnh `vaultcenter-backup enable` yêu cầu xác nhận trong terminal, mật khẩu cục bộ và cụm từ của một bản sao lưu đã được kiểm thử. Lệnh xác thực tập tin và so sánh nội dung với kho khóa trước khi ủy quyền.
- Chuỗi sao lưu dùng một salt Argon2id mới. VaultCenter chỉ lưu salt và khóa dẫn xuất của chuỗi, được mã hóa bằng khóa của hệ thống và gắn với danh tính của kho khóa và đích S3. Mỗi tập tin dùng một nonce ngẫu nhiên 192 bit và XChaCha20-Poly1305. Mật khẩu và cụm từ khôi phục nằm ngoài cấu hình.
- Khóa dẫn xuất cho phép mở các bản sao tự động của chuỗi đó. Hãy bảo vệ phiên cục bộ và vòng chìa khóa. Tiến trình tạo tập tin phải truy cập các giá trị trong bộ nhớ. Phần tích hợp với S3 chỉ nhận tập tin đã mã hóa.
- Ủy quyền kéo dài đến khi bị thu hồi. Tạo một bản sao lưu thủ công mới hoặc đổi mật khẩu cục bộ không làm đổi cụm từ của chuỗi tự động. Để thay cụm từ, hãy thu hồi quyền và ủy quyền một chuỗi mới với một bản sao gần đây của cùng kho khóa. Các phiên bản cũ vẫn đòi cụm từ đã tạo ra chúng.
- Bộ gửi dùng một thông tin đăng nhập riêng trong Secret Service và một bộ mô tả ẩn danh được niêm phong cho AWS CLI. Nó không dùng hồ sơ quản trị của máy. Quyền IAM cần thiết là `s3:PutObject` trên đối tượng `portable/VaultCenter.vcbackup`, với HTTPS và SSE-S3 AES256. Đừng cấp quyền đọc, liệt kê hay xóa cho bộ gửi. Việc khôi phục đòi hỏi một đăng nhập riêng có quyền đọc.
- Hãy dùng một bucket riêng tư, tắt ACL, bật quản lý phiên bản và chặn truy cập công khai. Hệ thống kiểm tra tài khoản và người dùng qua STS, chủ sở hữu mong đợi của bucket, phản hồi checksum SHA-256 và định danh phiên bản. Tập tin và biên nhận cục bộ chỉ được cập nhật sau khi S3 xác nhận. Một phản hồi bị mất có thể tạo thêm một phiên bản khi gửi lại.
- Quản lý phiên bản giữ lại các thế hệ trước. Người có quyền quản trị vẫn có thể xóa chúng. Dịch vụ không dùng Object Lock và không đặt hạn hết hạn hay xóa tự động.

## Vận hành trên máy đã cấu hình {#operacao-no-computador-configurado}

Lệnh phụ trợ `vaultcenter-backup` được biên dịch riêng trên Linux. Việc cài đặt dịch vụ là tùy chọn và cục bộ. Ứng dụng mặc định không kích hoạt tài khoản AWS và không tạo tài nguyên đám mây.

| Thành phần | Vị trí |
| --- | --- |
| Lệnh ủy quyền | `~/.local/bin/vaultcenter-backup` |
| Bộ tạo và bộ gửi | `~/.local/libexec/vaultcenter-backup` và `~/.local/libexec/vaultcenter-s3.py` |
| Cấu hình riêng tư | `~/.config/vaultcenter-s3/config.json` |
| Bản sao được xác nhận gần nhất | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Biên nhận S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Các unit của người dùng | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Biên nhận ghi ngày UTC, các số đếm, định danh phiên bản S3, đích đến và digest của tập tin đã mã hóa. Dấu `~/.local/state/vaultcenter-s3/pending` cho biết lần thử gần nhất đã thất bại. Khi phiên đang mở, dịch vụ hiển thị thông báo lỗi tối đa một lần mỗi giờ. Một bản sao không có thay đổi không tạo lưu lượng tới AWS.

Để kiểm tra bộ giám sát và các lần thử gần đây, hãy dùng

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Để tạm dừng việc gửi, hãy dùng

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Để tiếp tục khi ủy quyền vẫn còn hiệu lực, hãy dùng

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Để hủy chuỗi sao lưu, hãy tạm dừng việc gửi và chạy `vaultcenter-backup revoke` trong terminal cục bộ. Lệnh này xóa ủy quyền đã mã hóa. Các bản sao lưu trước đó vẫn còn. Khi ngừng dùng máy hẳn, hãy vô hiệu hóa cả thông tin đăng nhập riêng trong IAM và xóa mục trong Secret Service. Thu hồi quyền cục bộ không làm vô hiệu các thông tin đăng nhập mạng.

## Kiểm thử tách biệt {#teste-isolado}

Bài kiểm thử dùng một thư mục tạm trong bộ nhớ, một vòng chìa khóa khác và một mô phỏng API S3 không có kết nối mạng. Cần Linux, Bubblewrap, Secret Service của GNOME, D-Bus, Python 3 và pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
