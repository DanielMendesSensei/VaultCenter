# Bắt đầu

Hướng dẫn này đưa bạn đi từ lần mở khóa đầu tiên đến khi một chương trình nhận được đúng khóa. Mất khoảng mười phút. Nếu muốn xem ứng dụng chạy trước, hãy bắt đầu với [bản trình diễn bằng dữ liệu mẫu](#experimentar-com-dados-de-exemplo).

## Tạo mật khẩu cục bộ {#criar-a-senha-local}

Mở VaultCenter trong phiên đồ họa của bạn và tạo một mật khẩu dài ít nhất 12 ký tự. Mật khẩu này mở khóa cửa sổ và bảo vệ các thao tác nhạy cảm, trong ứng dụng lẫn terminal. Ai đã dùng phiên bản 0.1 thì đăng nhập bằng chính mật khẩu cũ.

Ngôn ngữ theo hệ thống ở lần mở đầu tiên. Để đổi, hãy dùng bộ chọn ngay trên màn hình đăng nhập hoặc sau đó vào **Cài đặt**.

## Lưu khóa đầu tiên {#guardar-a-primeira-chave}

1. Trong **Kho khóa cục bộ**, mở **Khóa** và nhấp **Khóa mới**. Khi kho còn trống, nút này có tên **Tạo khóa**.
2. Ở **Đường dẫn kho**, chọn một tên cho biết khóa dùng để làm gì, chẳng hạn `/local/shared/model`. Dán giá trị vào **Giá trị khóa**.
3. Lưu lại. Khóa xuất hiện trong danh sách với phiên bản `v1`.

Để kiểm tra lại giá trị sau này, **Hiện khóa** hiển thị nội dung trong 15 giây, còn **Sao chép khóa** cố gắng xóa bản sao khỏi bảng nhớ tạm sau 30 giây. Cả hai thao tác đều yêu cầu mật khẩu cục bộ.

Để đưa vào cả một tập tin, hãy dùng **Nhập tập tin .env**. Ứng dụng hiển thị các tên biến, chỉ ra các mục trùng lặp và để bạn chọn đích cho từng biến. Tập tin gốc vẫn ở nguyên chỗ, và việc nhập từ chối ghi đè một giá trị khác đã được lưu.

!!! warning "Vòng chìa khóa phải sẵn sàng"
    Trên Linux, kho khóa dùng Secret Service của phiên, chẳng hạn GNOME Keyring. Nếu ứng dụng báo vòng chìa khóa không khả dụng, hãy mở khóa vòng chìa khóa rồi thử lại. Xem [Khắc phục sự cố](troubleshooting.md#chaveiro-indisponivel).

## Liên kết khóa với một dự án {#ligar-a-chave-a-um-projeto}

1. Trong **Dự án**, đăng ký thư mục của dự án và môi trường, thường là `dev`.
2. Nhấp **Liên kết** và gắn tên mà chương trình mong đợi, chẳng hạn `MODEL_KEY`, với đường dẫn `/local/shared/model`.
3. Lặp lại ở dự án khác nếu muốn. Mỗi dự án có thể dùng một tên khác nhau cho cùng một khóa.

| Dự án | Biến nhận được | Nguồn |
| --- | --- | --- |
| Trình soạn thảo | `MODEL_KEY` | `/local/shared/model` |
| Trình lập chỉ mục | `API_KEY` | `/local/shared/model` |

## Cho phép và chạy {#autorizar-e-executar}

VaultCenter chỉ trao giá trị cho lệnh mà bạn đã xem xét. Hãy kiểm tra tệp thực thi, thư mục và đối số trước khi cho phép. Việc cho phép có thời hạn và tự hết hiệu lực khi bạn đổi thư mục hoặc các liên kết của dự án.

Trong terminal, quy trình như sau:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Chương trình nhận các biến trong môi trường của nó. Khi khóa có phiên bản mới, chương trình sẽ nhận phiên bản mới ở lần chạy tiếp theo. Lệnh `vaultcenter -p editor doctor` chỉ ra chương trình nào vẫn đang dùng phiên bản cũ. Chi tiết nằm ở [VaultCenter trong terminal](cli.md#autorizar-e-executar).

## Tạo bản sao lưu đầu tiên {#criar-o-primeiro-backup}

Mở **Cài đặt → Tạo bản sao lưu**, xác nhận mật khẩu và chọn một cụm từ khôi phục dài ít nhất 16 ký tự. Hãy cất tập tin `.vcbackup` trên một thiết bị khác và cất cụm từ ở một nơi khác.

!!! danger "Chỉ có mật khẩu thì không khôi phục được gì"
    Các giá trị phụ thuộc vào khóa lưu trong vòng chìa khóa hệ thống. Nếu vòng chìa khóa gốc bị mất và không có bản sao lưu khôi phục được, mật khẩu VaultCenter không đưa các giá trị trở lại. [Hướng dẫn về kho khóa cục bộ](local-vault.md#criar-uma-copia) giải thích cách kiểm tra việc khôi phục.

## Thử với dữ liệu mẫu {#experimentar-com-dados-de-exemplo}

Ở màn hình đầu tiên, chọn **Thử với dữ liệu mẫu**. Bản trình diễn dùng giá trị tổng hợp, không gọi AWS, không mở tập tin bí mật và không khởi chạy chương trình nào.

1. Chọn **OpenAI**. Hai dự án dùng cùng một khóa với các tên khác nhau.
2. Nhấp **Mô phỏng luân chuyển**. Phiên bản của khóa tăng lên và cả hai dự án được đánh dấu là lỗi thời.
3. Nhấp **Khởi động lại** chỉ ở một dự án. So sánh các phiên bản và mở **Lịch sử** để mô phỏng một lần khôi phục.

Bản trình diễn giữ trạng thái giữa các phiên. Kịch bản tương tự có sẵn trong terminal:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Các bước tiếp theo {#proximos-passos}

- Tìm hiểu thuật ngữ của ứng dụng ở [Khái niệm](concepts.md).
- Kết nối tài khoản AWS để chia sẻ khóa với nhóm ở [AWS Parameter Store](aws.md).
- Để tác nhân AI yêu cầu khóa mà không thấy giá trị ở [Tác nhân và MCP](agents.md).
- Cấu hình lời nhắc hết hạn ở [Luân chuyển và cảnh báo](rotation.md).
