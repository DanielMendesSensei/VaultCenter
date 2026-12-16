# Khái niệm

VaultCenter tách ba thứ thường bị trộn lẫn trong một tập tin `.env`: giá trị bí mật, tên mà mỗi chương trình mong đợi và quyền sử dụng giá trị đó. Trang này giải thích các thuật ngữ xuất hiện trong ứng dụng, CLI và MCP.

## Kho khóa {#cofre}

Một kho khóa (trong CLI gọi là không gian làm việc, chọn bằng `-w`) là nơi lưu các khóa. Có ba loại:

| Kho khóa | Nơi lưu giá trị | Khi nào dùng |
| --- | --- | --- |
| **Kho khóa cục bộ** | Trong tập tin `local.sqlite3` trên máy này, được mã hóa bằng một khóa lưu trong vòng chìa khóa hệ thống | Mặc định. Hoạt động ngoại tuyến. Đường dẫn bắt đầu bằng `/local/`. |
| **Tài khoản AWS** | Trong AWS Systems Manager Parameter Store, dưới dạng `SecureString` | Để chia sẻ khóa với một nhóm. Mỗi kho AWS gắn với một hồ sơ, một tài khoản, một vùng và một tiền tố. |
| **Bản thử nghiệm** | Không ở đâu cả: các giá trị là giá trị tổng hợp | Để làm quen với ứng dụng mà không cần thông tin đăng nhập. |

Trong CLI, bỏ `-w` luôn chọn kho khóa cục bộ. Thư mục hiện tại không bao giờ tự chọn một tài khoản AWS.

## Khóa và phiên bản {#chave-e-versao}

Khóa là một giá trị bí mật được lưu tại một đường dẫn, chẳng hạn `/local/shared/model` hoặc `/equipe/dev/shared/model`. Mỗi lần ghi tạo ra một phiên bản mới (`v1`, `v2`...). Lịch sử giữ các phiên bản trước, và một lần khôi phục sao chép phiên bản cũ thành phiên bản mới, không xóa gì cả.

Đổi giá trị trong VaultCenter không cấp phát hay thu hồi thông tin đăng nhập ở dịch vụ gốc. Phần đó phụ thuộc vào nhà cung cấp; xem [Nhà cung cấp](providers.md).

## Dự án, môi trường và liên kết {#projeto-ambiente-e-vinculo}

- **Dự án** là một thư mục đã đăng ký cùng một cái tên, chẳng hạn `editor`.
- **Môi trường** tách các cấu hình của cùng một dự án, chẳng hạn `dev` và `prod`. Mặc định là `dev`.
- **Liên kết** gắn tên một biến với đường dẫn của một khóa, ví dụ `MODEL_KEY=/local/shared/model`.

Nhiều dự án có thể trỏ đến cùng một khóa bằng các tên khác nhau. Khi khóa thay đổi, tất cả đều nhận phiên bản mới ở lần chạy tiếp theo, và phần chẩn đoán cho biết dự án nào vẫn chạy với phiên bản trước.

## Ủy quyền {#autorizacao}

Một ủy quyền cho phép đúng một lệnh (tệp thực thi, đối số và thư mục) nhận các giá trị của một dự án và môi trường. Ủy quyền có thời hạn và mất hiệu lực khi thư mục, các liên kết hoặc tệp thực thi thay đổi. Phần lõi kiểm tra SHA-256 của tệp thực thi trước mỗi lần chạy.

Có ba luồng ủy quyền, độc lập với nhau:

| Luồng | Ai dùng | Phê duyệt ở đâu |
| --- | --- | --- |
| Tác vụ của CLI | `vaultcenter run` | Mật khẩu và xác nhận trong terminal, từ 1 đến 1440 phút |
| Tác vụ cố định của MCP | Một tác nhân AI, với `vaultcenter_run` | Phê duyệt cùng tác vụ đó qua CLI |
| Chương trình cục bộ | `vaultcenter-app` trên Linux | Xem xét trong terminal, mặc định 24 giờ |

## Yêu cầu của AI {#pedidos-da-ia}

Một tác nhân kết nối qua MCP có thể yêu cầu tạo, lưu, nhập hoặc liên kết các khóa. Yêu cầu vào hàng đợi **Yêu cầu của AI** trong ứng dụng và hết hạn sau 15 phút. Bạn phê duyệt bằng mật khẩu cục bộ và xác nhận của hệ thống. Tác nhân chỉ nhận kết quả: tên và đường dẫn đã được phê duyệt, không bao giờ là giá trị. Xem [Tác nhân và MCP](agents.md).

## Sao lưu di động và tệp kê khai {#backup-portatil-e-manifesto}

- **Bản sao lưu di động** (`.vcbackup`) chứa tất cả các phiên bản của các khóa cục bộ, được bảo vệ bằng một cụm từ khôi phục. Nó không chứa dự án, liên kết hay ủy quyền.
- **Tệp kê khai** (`vault.toml`) chỉ chứa các tham chiếu của một dự án: tên biến và đường dẫn, không có giá trị. Dùng để tạo lại các liên kết trên máy khác.

## Dữ liệu nằm ở đâu {#onde-ficam-os-dados}

- **Kho khóa cục bộ:** mỗi phiên bản nằm trong `local.sqlite3`, với giá trị được mã hóa bằng XChaCha20-Poly1305. Khóa ngẫu nhiên 256 bit nằm trong vòng chìa khóa hệ thống.
- **AWS:** các tham số nằm trong Parameter Store dưới dạng `SecureString`. VaultCenter kiểm tra tài khoản qua STS trước khi truy cập SSM. Tham số mới dùng tầng Standard và khóa KMS được cấu hình cho việc ghi, hoặc khóa mặc định của SSM.
- **Trên máy này:** SQLite lưu các hồ sơ theo tên, tài khoản, vùng, đường dẫn, liên kết, các phiên bản đã quan sát, ủy quyền và sự kiện. Lịch sử giữ tối đa 200 sự kiện cho mỗi kho. Trên Linux, thư mục mặc định là `~/.local/share/vaultcenter`.
- **Mật khẩu cục bộ** bảo vệ cửa sổ và các thao tác đặc quyền trong terminal. Các ủy quyền đang còn hiệu lực vẫn hoạt động khi cửa sổ bị khóa.

Một chương trình được cho phép có thể đọc và truyền đi các biến mà nó nhận. Việc xuất tường minh tạo ra một tập tin văn bản thuần. Các giới hạn đầy đủ nằm ở [mô hình bảo mật](security.md).
