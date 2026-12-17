---
title: Kho khóa cục bộ
---

# Kho khóa cục bộ và khôi phục

Để kết nối các chương trình phát triển trên Linux, xem [ủy quyền ứng dụng cục bộ](local-apps.md).

## Lần mở đầu tiên {#primeira-abertura}

Mở VaultCenter trong phiên đồ họa của bạn. Mật khẩu cục bộ, dài tối thiểu 12 ký tự, kiểm soát việc mở khóa và các thao tác được bảo vệ. Hệ điều hành lưu một khóa mã hóa ngẫu nhiên cho mỗi bản cài đặt. Ứng dụng không yêu cầu đăng ký, máy chủ hay hồ sơ AWS. Lần truy cập kho khóa đầu tiên có thể yêu cầu bạn mở khóa vòng chìa khóa của phiên.

| Hệ thống | Dịch vụ vòng chìa khóa | Xác thực |
| --- | --- | --- |
| Linux | Secret Service qua phiên D-Bus, chẳng hạn GNOME Keyring | Đã kiểm thử trên Fedora |
| macOS | Keychain | Đã cấu hình tích hợp, chưa kiểm thử gốc |
| Windows | Trình quản lý thông tin xác thực | Đã cấu hình tích hợp, chưa kiểm thử gốc |

Nếu vòng chìa khóa không khả dụng, hãy kiểm tra phiên đăng nhập đồ họa, mở khóa vòng chìa khóa và thử lại. Ứng dụng từ chối lưu giá trị khi không có bảo vệ. Nếu mục gốc trong vòng chìa khóa đã biến mất, hãy giữ nguyên thư mục cũ và dùng một bản sao lưu trên bản cài đặt khác. Xóa danh mục hoặc cài lại ứng dụng không khôi phục được khóa.

## Tạo một bản sao {#criar-uma-copia}

1. Chọn **Kho khóa cục bộ** và mở **Cài đặt → Tạo bản sao lưu**.
2. Xác nhận mật khẩu cục bộ. Chọn một cụm từ khôi phục dài, riêng biệt, tối thiểu 16 ký tự, và xác nhận nó.
3. Chọn một tập tin mới có phần mở rộng `.vcbackup`. Cất bản sao trên một thiết bị khác và cất cụm từ ở nơi riêng. Cập nhật bản sao sau khi đổi khóa.
4. Để kiểm tra, hãy khôi phục bản sao vào một kho khóa trống. Đối chiếu số lượng khóa và các phiên bản qua lịch sử.

Tập tin chứa đường dẫn, giá trị, số phiên bản và ngày của tất cả các phiên bản cục bộ. Các mục nằm ngoài bản sao lưu gồm hồ sơ AWS, tham số SSM, khóa của hệ thống, bộ xác minh mật khẩu, sự kiện, thư mục, dự án, liên kết và lệnh được ủy quyền. Dùng [tệp kê khai tham chiếu](cli.md#transportar-apenas-referencias) nếu bạn cũng cần chuyển các liên kết. Hãy xem lại từng dự án trước khi ủy quyền lại các lệnh.

## Khôi phục trên máy khác {#recuperar-em-outro-computador}

Đặt mật khẩu cho bản cài đặt mới. Trên màn hình kho khóa cục bộ còn trống, chọn **Khôi phục bản sao lưu**. Nhập mật khẩu của bản cài đặt này và cụm từ đã bảo vệ bản sao. Chọn tập tin và xác nhận. Quá trình khôi phục kiểm tra tính xác thực của tập tin, mã hóa lại tất cả các phiên bản bằng khóa của đích đến và ghi toàn bộ trong một giao dịch. Cụm từ sai, tập tin hỏng hoặc kho đã có khóa sẽ làm thao tác dừng lại.

Nếu máy gốc đã mất quyền truy cập vòng chìa khóa, hãy giữ nguyên các tập tin cũ. Bạn có thể mở một bản cài đặt khác mà không ghi đè chúng. Trên Linux, chọn một thư mục mới và luôn dùng cùng một đường dẫn tuyệt đối khi quay lại bản cài đặt đó.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

Mật khẩu VaultCenter, tập tin cơ sở dữ liệu hoặc một bản sao không có cụm từ đều không đủ để khôi phục các giá trị. Đừng công bố bản sao lưu, kể cả khi nó đã được mã hóa.

## Bản sao tự động trên Linux {#copias-automaticas-no-linux}

[Dịch vụ tùy chọn cho S3](s3-backup.md) tạo các bản sao khôi phục được bằng cùng cụm từ của chuỗi sao lưu. Việc kích hoạt cần một bản sao gần đây, mật khẩu cục bộ và một ủy quyền độc lập trong terminal. Dịch vụ phải được cài đặt và cấu hình riêng.

## Nâng cấp từ phiên bản 0.1 {#atualizar-da-versao-0-1}

Ứng dụng giữ lại các mục đăng ký tài khoản, dự án, tham chiếu và mật khẩu. Kho khóa cục bộ bắt đầu trống. Nếu `local` từng là tên của một tài khoản AWS, ứng dụng chọn tên trống kế tiếp, chẳng hạn `local-2`. Trong CLI, bỏ `-w` luôn chọn kho khóa của thiết bị. Các đường dẫn cục bộ bắt đầu bằng `/local/`.

Lần mở danh mục đầu tiên sẽ xóa các phê duyệt cũ của lệnh thật và giới hạn lịch sử ở 200 sự kiện gần nhất cho mỗi kho. Cơ sở dữ liệu tổng hợp của bản trình diễn có thể bị hạ quyền từ 0644 xuống 0600. Với một danh mục thật được khôi phục trên Linux, ứng dụng yêu cầu một thư mục riêng của người dùng, thường là 0700, và các tập tin riêng tư, thường là 0600. Hãy kiểm tra chủ sở hữu và nguồn gốc của một bản sao lưu trước khi sửa quyền. Liên kết tượng trưng tới các tập tin này không được chấp nhận.

## Định dạng phiên bản 1 {#formato-da-versao-1}

Các giá trị trong SQLite dùng XChaCha20-Poly1305 với khóa 256 bit và nonce ngẫu nhiên 192 bit cho mỗi lần ghi. Phần xác thực gắn mỗi giá trị với danh tính của bản cài đặt, đường dẫn, phiên bản và ngày. Tên, phiên bản và ngày hiển thị rõ trong cơ sở dữ liệu cục bộ. Việc kiểm tra bảo vệ các bản ghi được đọc, nhưng không ngăn người kiểm soát ổ đĩa xóa một tập tin hoặc đặt lại một phiên bản trước đó của toàn bộ cơ sở dữ liệu.

Bản sao lưu tối đa 64 MiB bắt đầu bằng `VCBACK01`, salt 16 byte và nonce 24 byte. Salt được sinh ngẫu nhiên cho mỗi bản sao lưu thủ công và một lần cho mỗi chuỗi tự động. Mỗi tập tin nhận một nonce ngẫu nhiên mới. Cấu hình Argon2id v19 dùng 64 MiB, ba vòng lặp, một luồng và đầu ra 32 byte. Toàn bộ nội dung được xác thực bằng XChaCha20-Poly1305. Ứng dụng mở tập tin trong bộ nhớ và không ghi tập tin văn bản thuần tạm thời.
