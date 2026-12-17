# Phiên bản

VaultCenter tuân theo quy tắc đánh số phiên bản ngữ nghĩa. Các gói của từng phiên bản đã phát hành nằm ở [trang phiên bản của GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), kèm tập tin `SHA256SUMS`. Bản 0.7.3 và 0.7.2 ra mắt ngày 17/12/2026 và bản 0.7.1 ra mắt ngày 16/12/2026; các phiên bản còn lại bên dưới ra mắt ngày 15/12/2026.

## 0.7.3 {#0-7-3}

Rà soát các thông báo của ứng dụng.

- Các thông báo của giao diện đã được rà soát ở 20 ngôn ngữ. Có những từ mang nghĩa khác, những câu nói ngược với bản gốc và những đoạn viết bằng ngôn ngữ chuẩn lân cận thay vì biến thể của ngôn ngữ đó.
- Các trang của tài liệu này đã theo các nhãn mới ở 16 ngôn ngữ.

Các bản dịch chưa được người bản ngữ xem lại.

## 0.7.2 {#0-7-2}

Ngôn ngữ của ứng dụng và của MCP App.

- Thẻ MCP App giờ hiển thị bằng 50 ngôn ngữ của ứng dụng. Thẻ theo ngôn ngữ của máy khách AI và viết từ phải sang trái ở những ngôn ngữ cần như vậy.
- Các nhãn của giao diện đã được sửa ở 46 ngôn ngữ. Có những từ mang nghĩa khác, do dịch máy, và có khái niệm mang hai hoặc ba tên.
- Ví dụ trong trường Dự án, lệnh `aws login`, tập tin `desktop.phc` và số phiên bản không còn bị dịch nữa.

Các bản dịch chưa được người bản ngữ xem lại. Thẻ nằm sẵn trong `vaultcenter`. Sau khi cập nhật, hãy khởi động lại máy khách AI để tiến trình MCP nạp phiên bản mới.

## 0.7.1 {#0-7-1}

Sửa lỗi MCP App.

- Thẻ xem xét hoạt động trở lại trên Claude và Codex. Ở các phiên bản 0.6.0 và 0.7.0, máy khách chặn script của thẻ vì mã băm của nó trong chính sách bảo mật (CSP) đã lỗi thời.
- Thẻ được đổi tên thành MCP App và theo design system của ứng dụng.
- Một bài kiểm thử mới so sánh mã băm của script với CSP và với phiên bản đã phát hành, để lỗi này không quay lại.

Thẻ nằm sẵn trong `vaultcenter`. Sau khi cập nhật, hãy khởi động lại máy khách AI để tiến trình MCP nạp phiên bản mới.

## 0.7.0 {#0-7-0}

Luân chuyển khóa và thông tin đăng nhập tạm thời.

- Cảnh báo hết hạn và lịch sử theo từng khóa ở **Kho khóa cục bộ → Khóa → Luân chuyển và cảnh báo**.
- Tạo định kỳ các bí mật nội bộ tương thích, với chính sách được phê duyệt cho từng khóa.
- Luân chuyển tùy chọn các khóa mới của tài khoản dịch vụ OpenAI.
- `vaultcenter-session`: các phiên AWS STS từ 15 đến 60 phút cho một chương trình đã được phê duyệt trong terminal.
- Ma trận [khả năng theo nhà cung cấp](providers.md).

Các ủy quyền luân chuyển và phiên cần xác nhận cục bộ, ngoài MCP. Các khóa được nhập vẫn chỉ có lời nhắc.

## 0.6.0 {#0-6-0}

Sao lưu tự động lên S3.

- Dịch vụ tùy chọn cho Linux gửi một bản sao mã hóa mới sau mỗi thay đổi trong kho khóa.
- Trình cài đặt dịch vụ giờ đi kèm trong RPM, DEB và gói đầy đủ.
- Sửa lỗi: các đường dẫn dài không còn làm tràn các dòng khóa và dự án.

## 0.5.0 {#0-5-0}

Xem xét qua cuộc trò chuyện và theo nhóm.

- Thẻ MCP App mở phần xem xét trong ứng dụng và theo dõi trạng thái và thời hạn của yêu cầu, không hiển thị giá trị.
- Xem xét theo nhóm tối đa 20 dự án phát triển với một mật khẩu và một xác nhận duy nhất.
- `vaultcenter-app`: ủy quyền cho các chương trình cục bộ trên Linux, tách biệt với MCP.

## 0.4.0 {#0-4-0}

Ngôn ngữ và dự án theo thư mục.

- Giao diện có 50 ngôn ngữ, đổi ngôn ngữ không cần mạng.
- **Cài đặt → Giới thiệu về VaultCenter**, với phiên bản, giấy phép và mã nguồn.
- Bản đồ dự án riêng tư để dùng cùng một máy khách MCP trong nhiều thư mục, với việc đăng ký được phê duyệt trong ứng dụng.

## 0.3.0 {#0-3-0}

Yêu cầu của AI.

- Hàng đợi **Yêu cầu của AI**: tác nhân yêu cầu tạo, lưu, nhập hoặc liên kết, và bạn phê duyệt bằng mật khẩu và xác nhận của hệ thống.
- Yêu cầu hết hạn sau 15 phút. Thay đổi liên kết sẽ thu hồi các ủy quyền của môi trường đó.

## 0.2.0 {#0-2-0}

Kho khóa cục bộ làm mặc định. Phiên bản nội bộ, không có gói phát hành.

- Kho khóa cục bộ được mã hóa với khóa nằm trong vòng chìa khóa hệ thống. AWS trở thành tùy chọn.
- Sao lưu di động được bảo vệ bằng cụm từ khôi phục.
- Các ủy quyền cũ của chương trình thật hết hạn khi chuyển đổi.

## 0.1.0 {#0-1-0}

Phiên bản đầu tiên: ứng dụng máy tính bằng Rust và Tauri, CLI và máy chủ MCP để sắp xếp bí mật của các dự án trong AWS Parameter Store.
