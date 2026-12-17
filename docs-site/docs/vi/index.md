---
title: Trang chủ
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Một khóa cho nhiều dự án, không còn tập tin `.env` rải rác khắp ổ đĩa

VaultCenter lưu các bí mật phát triển trên máy của bạn, được mã hóa bằng vòng chìa khóa hệ thống, và chỉ trao từng giá trị cho đúng chương trình mà bạn đã cho phép. Khi cần chia sẻ với cả nhóm, hãy kết nối AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Cài đặt](install.md){ .md-button .md-button--primary }
[:lucide-bot: Cài đặt bằng AI của bạn](ai-setup.md){ .md-button }
[:lucide-circle-play: Bắt đầu](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Màn hình khóa của VaultCenter: khóa OpenAI ở phiên bản 2 và cấp cho hai dự án, một dự án đã cập nhật và một dự án vẫn ở phiên bản 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Phiên bản 0.7.3 · Linux x86-64 · giấy phép MIT</span>

## Bạn có thể làm gì {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Kho khóa cục bộ**

    ---

    Tạo khóa, nhập tập tin `.env` và lưu từng phiên bản bằng XChaCha20-Poly1305. Hoạt động ngoại tuyến và không yêu cầu tài khoản ở bất kỳ đâu.

    [Kho khóa cục bộ và khôi phục](local-vault.md)

-   :lucide-folder:{ .lg } **Dự án và liên kết**

    ---

    Gắn cùng một khóa vào nhiều dự án, mỗi dự án dùng tên biến mà chương trình mong đợi, và xem dự án nào vẫn đang dùng phiên bản cũ.

    [Khái niệm](concepts.md)

-   :lucide-bot:{ .lg } **Yêu cầu của AI**

    ---

    Tác nhân AI yêu cầu tạo, lưu, nhập hoặc liên kết một khóa qua MCP. Bạn phê duyệt trong ứng dụng, bằng mật khẩu và xác nhận của hệ thống. Giá trị không bao giờ đi qua cuộc trò chuyện.

    [Tác nhân và MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Luân chuyển và cảnh báo**

    ---

    Nhận lời nhắc khi khóa sắp hết hạn, định kỳ tạo bí mật nội bộ mới và gia hạn khóa của tài khoản dịch vụ OpenAI.

    [Luân chuyển và cảnh báo](rotation.md)

-   :lucide-cloud:{ .lg } **AWS tùy chọn**

    ---

    Kết nối một tiền tố Parameter Store theo hồ sơ, tài khoản và vùng, hoặc trao cho chương trình một phiên AWS hết hạn sau vài phút.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Bản sao lưu được mã hóa**

    ---

    Tạo một bản sao được bảo vệ bằng cụm từ khôi phục và, trên Linux, gửi bản sao mới lên bucket S3 của bạn sau mỗi thay đổi.

    [Sao lưu tự động lên S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    CLI `vaultcenter` dùng chung kho khóa với ứng dụng: nhập khóa, liên kết, kiểm tra phiên bản và chạy các tác vụ đã được cho phép.

    [VaultCenter trong terminal](cli.md)

-   :lucide-languages:{ .lg } **50 ngôn ngữ**

    ---

    Giao diện theo ngôn ngữ của hệ thống và hoạt động không cần mạng. Tài liệu này có cùng các ngôn ngữ đó.

    [Ngôn ngữ](languages.md)

</div>

## Cách hoạt động {#como-funciona}

1. **Bạn lưu khóa một lần.** Giá trị được mã hóa trong kho khóa cục bộ. Khóa mã hóa nằm trong vòng chìa khóa hệ thống, bên ngoài cơ sở dữ liệu.
2. **Mỗi dự án trỏ đến khóa đó.** Trình soạn thảo nhận `MODEL_KEY` và trình lập chỉ mục nhận `API_KEY`, cả hai đều đọc từ `/local/shared/model`.
3. **Chỉ chương trình được cho phép mới nhận giá trị.** Bạn kiểm tra tệp thực thi, thư mục và đối số, cho phép rồi chạy. Ở lần chạy tiếp theo, chương trình đã nhận phiên bản khóa mới.

!!! tip "Không cần thông tin đăng nhập để dùng thử"
    Ở màn hình đầu tiên của ứng dụng, hãy chọn **Thử với dữ liệu mẫu**. Bản trình diễn dùng giá trị giả, không gọi AWS và không khởi chạy chương trình nào. Các bước chi tiết nằm ở [Bắt đầu](quickstart.md#experimentar-com-dados-de-exemplo).

## Trước khi dùng với dữ liệu thật {#antes-de-usar-com-dados-reais}

Ứng dụng máy tính đã được kiểm thử trên Fedora 44 x86-64. Windows và macOS chưa được xác thực. Một chương trình được cho phép có thể đọc và truyền đi các biến mà nó nhận, vì vậy chỉ cho phép những gì bạn đã xem xét. Hãy đọc [mô hình bảo mật](security.md) trước khi đưa bí mật của môi trường production vào kho khóa.
