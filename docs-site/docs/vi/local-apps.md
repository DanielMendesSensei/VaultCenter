---
title: Chương trình cục bộ
---

# Chương trình cục bộ trên Linux

Tệp nhị phân tùy chọn `vaultcenter-app` khởi chạy các chương trình gắn với các dự án phát triển của kho khóa cục bộ. Chủ sở hữu kho khóa thực hiện việc xem xét trong một terminal. Quyền này độc lập với các phê duyệt lệnh của MCP và không thêm công cụ nào vào máy chủ MCP.

## Trước khi dùng {#antes-de-usar}

Chỉ dùng trong một phiên cá nhân và với một bộ điều hợp mà bạn đã xem xét mã. Mỗi bộ điều hợp là một chương trình Python cục bộ. Nó nhận giá trị của các biến qua môi trường. Mã của ứng dụng và các tiến trình con có thể truy cập thông tin đăng nhập. Chỉ chọn những tên cần thiết và loại các biến khỏi môi trường của những tiến trình con không dùng đến chúng. Bất kỳ tiến trình nào của cùng người dùng chạy được trình khởi chạy đều có thể yêu cầu một hồ sơ đã được cho phép. Hãy bảo vệ cả tài khoản hệ thống đó.

Trình khởi chạy kiểm tra đường dẫn, danh tính thư mục, các liên kết, trình thông dịch, bộ điều hợp và các tập tin được liệt kê trong hồ sơ. Việc kiểm tra không tự động bao quát mọi phần phụ thuộc và không ngăn một tiến trình khác của cùng tài khoản hoán đổi tập tin đồng thời. Hãy dùng các thư mục riêng tư và tránh những dự án chạy mã của bên thứ ba mà chưa được xem xét. Việc cách ly mạng phải được hiện thực trong bộ kiểm tra của từng dự án. Tùy chọn `check` đóng đầu vào chuẩn và loại bỏ các đầu ra.

## Chuẩn bị một hồ sơ {#preparar-um-perfil}

Biên dịch bằng `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Cài tệp nhị phân vào một thư mục cá nhân được bảo vệ. Tạo một thư mục riêng tư trong `~/.local/lib/vaultcenter/consumers/` cho các bộ điều hợp của bạn. Mỗi tập tin phải có quyền `0600` hoặc `0700`. Python của hệ thống chạy tập tin với `-I -B`. Không có trình thông dịch lệnh nào giữa trình khởi chạy và bộ điều hợp.

Hãy cất kế hoạch trong một tập tin JSON riêng tư, nằm ngoài kho mã nguồn. Dùng đường dẫn tuyệt đối thật. Ví dụ giả định dự án đã được đăng ký trong môi trường `dev`.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

Trường `names` bị thiếu hoặc để trống sẽ bao gồm mọi liên kết. Trường `source` chỉ ra tập tin dùng cho lần so sánh ban đầu. Khi `forward` được bật, bộ điều hợp phải xác thực các đối số trước khi dùng. Đừng bao giờ chấp nhận một chương trình tùy ý, một lệnh shell, một thư mục plugin hay một tập tin cấu hình do bên gọi chọn. Đừng đưa thông tin đăng nhập vào các đối số.

## Kiểm tra và cho phép {#conferir-e-autorizar}

Ở bước phê duyệt cục bộ, gõ `ATIVAR` và dùng mật khẩu của VaultCenter. Phần gõ được ẩn đi. Bạn có thể thử tối đa ba lần cho mỗi lần xem xét hoặc nhấn Enter khi ô còn trống để hủy.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

Tùy chọn `--compare` đối chiếu các giá trị đã liên kết trong kho khóa với tập tin gốc trước khi ghi nhận các ủy quyền. Chỉ cần một điểm khác biệt là cả lô bị hủy. Một bài kiểm tra hữu ích nên mở trình nạp của ứng dụng với một bản sao riêng tư của cấu hình không có các dòng đã chuyển. Hãy kiểm tra kết quả trước khi gỡ các dòng đó khỏi bản gốc. Hãy cất một bản sao được mã hóa và lặp lại bài kiểm tra sau khi đổi.

Để bao gồm các hồ sơ dùng thông thường, hãy xem lại cùng kế hoạch và phê duyệt mà không có `--checks-only`. Thời hạn mặc định là 24 giờ. Tùy chọn tường minh `--until-revoked` giữ các hồ sơ được cho phép cho đến khi bị thu hồi hoặc các liên kết thay đổi. Sau khi dọn dẹp các tập tin, hãy bỏ `--compare` khi gia hạn. Một thay đổi trong tập tin đã được ghim sẽ chặn việc chạy cho đến khi xem xét lại.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

Việc thu hồi chỉ ảnh hưởng đến các lần chạy mới. Các tiến trình đang chạy có thể tiếp tục với thông tin đăng nhập trước đó cho đến khi khởi động lại. Các hồ sơ không đi kèm trong bản sao di động của kho khóa. Hãy giữ kế hoạch và các bộ điều hợp riêng và xem lại các quyền khi khôi phục một bản cài đặt.

## Thêm các định danh sau khi chuyển {#acrescentar-identificadores-depois-da-migracao}

Khi một định danh công khai có cùng nội dung với một thông tin đăng nhập thử nghiệm, hãy giữ các tham chiếu riêng biệt. Nhờ vậy, đổi thông tin đăng nhập không làm thay đổi định danh. Chuẩn bị một kế hoạch có mọi hồ sơ của một dự án duy nhất, cùng một thư mục và cùng một tập tin nguồn. Dùng `review` trước `approve` với tùy chọn `--add-id=EXAMPLE_CLIENT_ID`. Tùy chọn này có thể lặp lại cho các tên kết thúc bằng `_CLIENT_ID` hoặc `_ACCESS_KEY_ID`. Mỗi biến có một tham chiếu riêng trong `/local/<projeto>/dev/`.

Phần xem xét hiển thị các tên và đích đến. Tập tin phải giữ nguyên cho đến khi xác nhận. Bản điều chỉnh mới của dự án làm mất hiệu lực các ủy quyền trước đó và chỉ ghi nhận các hồ sơ đã được phê duyệt. Thao tác không xóa các dòng khỏi tập tin nguồn. Hãy lặp lại các bài kiểm tra với cấu hình đã dọn sạch trước khi sửa tập tin. Cập nhật các tệp kê khai và các bản sao sau khi thay đổi.
