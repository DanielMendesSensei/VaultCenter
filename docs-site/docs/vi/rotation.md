---
title: Luân chuyển và cảnh báo
---

# Luân chuyển và cảnh báo trong kho khóa cục bộ

Bản cập nhật giữ nguyên các khóa hiện có. **Không có việc thay khóa tự động nào được bật sẵn.** VaultCenter hiển thị tuổi của các khóa cục bộ và cho phép chọn một chính sách cho từng tham chiếu. Chỉ riêng việc kết nối với Parameter Store không cấp quyền cấp phát hay thu hồi thông tin đăng nhập.

## Theo dõi thời hạn {#acompanhar-vencimentos}

1. Mở **Kho khóa cục bộ → Khóa → Luân chuyển và cảnh báo** ở khóa mong muốn. Kiểm tra đường dẫn, phiên bản và các ứng dụng liên kết.
2. Bật lịch và dùng lời nhắc cho các thông tin đăng nhập do dịch vụ bên ngoài cấp. Đặt khoảng cách từ 1 đến 365 ngày và thời gian nhắc trước ngắn hơn khoảng cách đó. Bạn cũng có thể nhập ngày hết hạn của phiên bản hiện tại ở nhà cung cấp.
3. Kiểm tra bản điều chỉnh, nhập mật khẩu cục bộ và chấp thuận hộp xác nhận gốc của hệ thống. Lịch sử của chính sách hiển thị 50 sự kiện gần nhất với ngày, kết quả và các phiên bản. Lịch sử giá trị được lưu riêng.

Lời nhắc kế tiếp lấy mốc nào đến trước giữa tuổi của phiên bản cục bộ và ngày đã nhập. Việc tính tuổi bắt đầu từ lần ghi cục bộ, có thể diễn ra sau thời điểm cấp. Ngày hết hạn đã nhập có hiệu lực đến hết ngày theo múi giờ địa phương và mất hiệu lực khi phiên bản thay đổi. Đừng chờ đến ngày cuối cùng để đổi một thông tin đăng nhập có thể hết hạn sớm hơn. Màn hình cũng đánh dấu các tham chiếu chưa có chính sách từ 83 ngày, với việc xem xét ở ngày thứ 90. Đây là cảnh báo về tuổi, không xóa hay thay đổi giá trị.

## Tạo một bí mật dùng nội bộ {#gerar-um-segredo-de-uso-interno}

Chỉ dùng **Tạo giá trị bí mật nội bộ mới** nếu mọi phía của tích hợp đều đọc cùng một tham chiếu và bạn có thể khởi động lại chúng một cách phối hợp. Thành phần cuối của đường dẫn phải là `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` hoặc `landing_bff_service_token`. Tên chỉ là một bộ lọc ban đầu. Hãy kiểm tra mục đích và định dạng mà chương trình đòi hỏi.

Tùy chọn này tạo 32 byte ngẫu nhiên, biểu diễn bằng 64 ký tự thập lục phân. Kho khóa xác thực phiên bản hiện tại, ghi bản ứng viên, đọc lại và đối chiếu giá trị trong cùng một giao dịch. Một lỗi sẽ hủy việc ghi. Phần xem xét bao gồm các dự án, môi trường và biến đã liên kết. Thay đổi phiên bản hoặc liên kết đòi hỏi xem xét lại. Để đổi sớm hơn, dùng **Luân chuyển ngay** trên một chính sách tạo giá trị đã được phê duyệt.

**Hãy khởi động lại các bên sử dụng.** Các tiến trình hiện có vẫn giữ môi trường cũ. Việc kiểm tra cục bộ bảo vệ lần ghi nhưng không thử các dịch vụ bên ngoài. Tránh tự động hóa một tích hợp không chịu được việc chuyển tiếp giữa các phiên bản. Với JWT, mã hóa dữ liệu, webhook, cơ sở dữ liệu và mật khẩu của bên thứ ba, hãy dùng lời nhắc và quy trình của bên cấp.

## OpenAI với tài khoản dịch vụ {#openai-com-conta-de-servico}

Tích hợp này là tùy chọn và đòi hỏi một tài khoản dịch vụ riêng trong một dự án OpenAI. Hãy ưu tiên [liên kết danh tính](https://developers.openai.com/api/docs/guides/workload-identity-federation) khi môi trường của bạn có thể bỏ một thông tin đăng nhập quản trị thường trực. VaultCenter 0.7.0 dùng [Admin API](https://developers.openai.com/api/docs/guides/api-keys) để tạo một tham chiếu mới. Nó không tiếp nhận các khóa cá nhân hay khóa đã có. Hãy kiểm tra quyền của tổ chức và các giới hạn hiệu lực trước khi bật.

Ví dụ dùng các định danh giả và chỉ cấp quyền đọc mô hình. Với một ứng dụng thật, hãy xem lại các phạm vi cần thiết và lặp lại `--scope` cho mỗi quyền bổ sung. Vai trò của tài khoản và khóa phải cho phép `api.model.read`. Đừng bao giờ đặt thông tin đăng nhập quản trị vào các đối số, tập tin dự án hay cuộc trò chuyện.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Kiểm tra kế hoạch trong terminal cục bộ. Việc phê duyệt bằng `ATIVAR` và mật khẩu của kho khóa cho phép lần cấp đầu tiên ngay lập tức và các lần đổi tiếp theo. Chỉ nhập khóa quản trị vào ô được ẩn. Khóa được mã hóa trên bản cài đặt này và nằm ngoài các liên kết, MCP và bản sao lưu di động.
2. Máy khách đòi xác nhận thời hạn hiệu lực, kiểm tra dự án, chủ sở hữu và trạng thái, rồi thử xác thực bằng cách liệt kê các mô hình. Truy vấn này không chạy suy luận. Nhà cung cấp có thể bỏ các phạm vi trong phản hồi. Hãy xem lại cả các quyền trong bảng điều khiển trước khi thay đổi một chính sách truy cập.
3. Liên kết `/local/managed/openai/exemplo` trong ứng dụng. Thử một lệnh đã được cho phép ở từng dự án và môi trường thực sự dùng đến tích hợp. Trong trình khởi chạy cục bộ, hãy dùng một phép kiểm tra nhận mọi liên kết. Chu kỳ đầu tiên chờ ít nhất một liên kết và các bản ghi thành công với phiên bản hiện tại.
4. Đến hạn, VaultCenter cấp, xác thực và ghi một phiên bản khác. Phiên bản trước ở trạng thái chờ. Hãy khởi động lại các tiến trình còn lại trước khi hoàn tất các bước kiểm tra. **Một lệnh thoát với mã 0 cho mỗi dự án và môi trường không chứng minh rằng mọi tiến trình đã chuyển sang.** Một lần kiểm tra xác thực và liên kết mới sẽ diễn ra trước việc thu hồi riêng khóa trước đó do VaultCenter tạo.
5. Hạn ở nhà cung cấp vẫn có hiệu lực nếu máy tính tắt, mạng lỗi, vòng chìa khóa bị khóa hoặc một bên sử dụng còn chờ. Hãy chọn thời hạn hiệu lực dài hơn khoảng cách đổi khóa, với khoảng dư đủ để kiểm thử. Sẽ không có lần cấp nào khác chừng nào lần đổi trước còn ở trạng thái chờ.

### Dừng hoặc đối soát một lỗi {#interromper-ou-reconciliar-uma-falha}

Nếu nhà cung cấp không xác nhận một lần cấp hoặc xóa, tính năng tự động sẽ dừng các lần thử mới của thao tác đó. Hãy kiểm tra trong bảng điều khiển tài khoản dịch vụ và tên `VaultCenter-<alias>-v<N>`. Một phản hồi không đầy đủ có thể có nghĩa là một khóa đã được tạo. Hãy xác định phiên bản nào đang được dùng trước khi gỡ thông tin đăng nhập. Đừng bao giờ lặp lại việc cấp một cách mù quáng.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Việc tắt đòi hỏi xác nhận và mật khẩu. Nó gỡ ủy quyền quản trị cục bộ và giữ nguyên các khóa đã cấp. Để khởi động lại sau khi tắt, hãy xem lại nhà cung cấp, dùng một alias khác và chuyển các liên kết. Sau khi khôi phục một bản sao lưu trên bản cài đặt khác, lịch sử được mã hóa vẫn khả dụng mà không nhập các chính sách hay ủy quyền của máy trước.

## Khi nào bộ lập lịch chạy {#quando-o-agendador-roda}

Khi ứng dụng máy tính đang mở, bộ lập lịch tra cứu các chính sách lúc khởi động và sau đó cứ 15 phút một lần. Cửa sổ có thể đang bị khóa. Vòng chìa khóa của phiên phải sẵn sàng. Đóng ứng dụng sẽ dừng bộ lập lịch này. Trên Linux, timer tùy chọn của người dùng kiểm tra mỗi giờ, kể cả khi ứng dụng máy tính đã đóng. Bản cập nhật không cài hay bật timer nào.

Lệnh `vaultcenter-rotate tick --notify` xử lý các hành động đã được cho phép mà đã đến hạn. **Nó có thể thực hiện các lần đổi khóa thật.** Đầu ra chỉ chứa các con số. Các thông báo tùy chọn dùng `/usr/bin/notify-send`. Cả hai cách chạy dùng chung một khóa chặn để tránh các chu kỳ đồng thời.

Để cài timer tùy chọn bằng các tập tin của gói RPM hoặc DEB, hãy kiểm tra nội dung các unit trước khi bật chúng. Với gói di động, hãy thay dòng đầu bằng thư mục đã giải nén. Nếu `~/.local/bin` đã có một tệp thực thi cùng tên, hãy kiểm tra nguồn gốc của nó trước khi thay thế.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Để dừng timer, chạy `systemctl --user disable --now vaultcenter-rotate.timer`. Hãy tắt cả chính sách của từng khóa để ngừng việc chạy qua ứng dụng máy tính. Timer được phân phối giả định thư mục dữ liệu mặc định trên Linux.

Xem thêm [các phiên AWS tạm thời](temporary-sessions.md), [khả năng theo nhà cung cấp](providers.md) và [các giới hạn bảo mật](security.md).
