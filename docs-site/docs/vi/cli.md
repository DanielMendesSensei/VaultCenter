---
title: Terminal
---

# VaultCenter trong terminal

Tệp nhị phân `vaultcenter` dùng chung danh mục, mật khẩu và liên kết với ứng dụng máy tính. Khi không có `-w`, đích đến là kho khóa cục bộ. Với các thao tác được bảo vệ, mật khẩu được đọc từ terminal mà không hiển thị lại. Lần dùng được bảo vệ đầu tiên cho phép bạn cấu hình mật khẩu. Siêu dữ liệu và việc chạy các tác vụ có ủy quyền còn hiệu lực vẫn khả dụng khi cửa sổ bị khóa.

Gói đầy đủ có hai chương trình tùy chọn. Dùng [`vaultcenter-rotate`](rotation.md) để xử lý các chính sách đã được phê duyệt và quản lý một tài khoản dịch vụ OpenAI. Dùng [`vaultcenter-session`](temporary-sessions.md) để ủy quyền một tác vụ bằng thông tin đăng nhập tạm thời của AWS. Trong các gói RPM và DEB, các chương trình này nằm ở `/usr/lib/vaultcenter/bin`.

## Kho khóa cục bộ {#cofre-local}

Chạy trong thư mục của dự án. Bản sao bao gồm tất cả các phiên bản của các khóa cục bộ. Hãy chọn một tập tin mới nằm ngoài dự án.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

Trên bản cài đặt có kho khóa trống, dùng `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Xem [hướng dẫn khôi phục](local-vault.md) trước khi đổi máy.

## Thử nghiệm không cần tài khoản AWS {#teste-sem-conta-aws}

Ở thư mục gốc của kho mã nguồn, cài CLI bằng Rust bản ổn định.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Hồ sơ `demo` chỉ lưu các phiên bản và dữ liệu giả. Lệnh `simular` cập nhật phiên bản được dùng mà không khởi chạy tiến trình. Bản trình diễn bỏ qua đầu vào của `save` và từ chối việc đọc và xuất các tập tin bí mật.

Mỗi lệnh chấp nhận `--help`. Dùng `--json` để nhận một dòng JSON cho mỗi kết quả. Môi trường mặc định là `dev`. Hãy chọn tường minh các tài khoản AWS và bản trình diễn bằng `-w`, và chọn dự án bằng `-p`. Thư mục hiện tại không bao giờ tự quyết định một tài khoản.

## Kết nối một tài khoản {#conectar-uma-conta}

Các ví dụ sau dùng tên giả. Cấu hình một hồ sơ trong AWS CLI v2 với các quyền tối thiểu cho tiền tố của bạn. Dùng `--sso` với IAM Identity Center. Bỏ tùy chọn này nếu hồ sơ dùng `aws login`. Đặt `ACCOUNT_ID` bằng 12 chữ số của tài khoản mong đợi và so sánh với kết quả của `identify` trước khi kết nối.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter xác thực danh tính ở STS và giới hạn các tham chiếu trong tiền tố đã chọn. Hồ sơ AWS và chính sách IAM cũng phải tuân theo sự phân tách đó. Hãy dùng các không gian làm việc khác nhau cho tài khoản cá nhân, công ty và các môi trường đòi hỏi mức truy cập khác nhau.

## Tạo và chia sẻ một khóa {#criar-e-compartilhar-uma-chave}

Lệnh `save` hỏi giá trị mà không hiển thị lại. Đừng đặt bí mật vào các đối số. Với `--stdin`, hãy đưa giá trị trực tiếp qua một kênh riêng tư từ tiến trình khác. Bộ đọc loại bỏ một ký tự xuống dòng ở cuối và chấp nhận tối đa 4096 byte. Một lần tạo thông thường sẽ thất bại nếu đường dẫn đã tồn tại.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Trong thư mục của mỗi dự án, dùng `init` một lần cho mỗi môi trường. Bên dưới, khối đầu áp dụng cho thư mục của trình soạn thảo và khối thứ hai cho thư mục của trình lập chỉ mục.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Các ứng dụng có thể dùng tên khác nhau cho cùng một tham số. `bind` gộp các tham chiếu. Để đổi đường dẫn của một liên kết có sẵn, hãy xem lại nguồn và dùng `bind --replace NOME=/caminho`. Để chỉ gỡ liên kết cục bộ, dùng `unbind NOME`. Việc đổi thư mục hoặc liên kết làm mất hiệu lực các ủy quyền chạy của môi trường đó.

Để điều tra các mục trùng đã được lưu ở những đường dẫn khác nhau, dùng `vaultcenter -w equipe compare --confirm`. Việc xác nhận cho phép đọc giải mã tối đa 60 tham số đã liên kết trong tài khoản đó. Việc so sánh diễn ra trong bộ nhớ và chỉ trả về các nhóm đường dẫn giống nhau. Không có tham chiếu nào được tự động thay đổi.

## Nhập và xuất {#importar-e-exportar}

Ở thư mục gốc của dự án, dùng `scan` để liệt kê tên các tập tin cục bộ và `import` không có `--apply` để đọc bản xem trước. Xem lại các tên, các dấu hiệu của dữ liệu nhạy cảm và các mục trùng. Việc phân loại theo tên chỉ là công cụ hỗ trợ cho việc xem xét.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Bộ đọc chấp nhận các tập tin thường UTF-8 tối đa 1 MiB, với tối đa 512 biến, ở các định dạng `.env`, `.env.sufixo` và `nome.env`. Việc nhập đòi hỏi một tập tin nằm trong dự án. Không chạy shell và không mở rộng biến.
- Lặp lại `--map` để chọn nhiều biến. Với `--apply`, CLI đọc lại tập tin, kiểm tra tính nhất quán của lần đọc đó trong lúc ghi và dùng các giá trị có mặt ở lần chạy này. Một bản xem trước trước đó không giữ chỗ cho phiên bản của tập tin.
- Một giá trị giống nhau ở đích có thể được dùng lại. Một giá trị khác sẽ chặn việc nhập. Lỗi mạng giữa chừng khi tạo nhiều mục có thể để lại một phần tham số trong SSM. Hãy kiểm tra `list` và `audit` trước khi lặp lại. Tập tin gốc được giữ nguyên.
- Chỉ xuất khi chương trình đòi hỏi dữ liệu trên đĩa. `vaultcenter -w equipe -p editor export .env.local --confirm` tạo một tập tin văn bản thuần mới trong thư mục dự án, với chế độ `0600` trên Unix. Các tập tin hiện có không bị thay thế. Hãy kiểm tra quyền của thư mục và các quy tắc loại trừ của Git.

## Cho phép và chạy {#autorizar-e-executar}

Xem lại tệp thực thi, thư mục, các script và các phần phụ thuộc. Dùng đường dẫn tuyệt đối khi có thể. Phê duyệt một trình quản lý gói cũng là cấp quyền truy cập vào mã mà nó khởi chạy. Các đối số là một phần của bản đăng ký cục bộ và không bao giờ được chứa bí mật.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Việc phê duyệt hỏi mật khẩu và một xác nhận trong terminal. Có hiệu lực 60 phút theo mặc định, trong khoảng từ 1 đến 1440 phút. Lệnh gọi phải lặp lại đúng lệnh và các đối số sau `--`. Phần lõi kiểm tra bản điều chỉnh, thư mục, các liên kết và SHA-256 của tệp thực thi. Các script do trình thông dịch nạp và các phần phụ thuộc vẫn thuộc trách nhiệm của bạn.

Khi cả ba luồng được nối với một terminal tương tác, chương trình nhận terminal đó. Nếu có luồng nào bị chuyển hướng, chế độ hạn chế của [tác nhân](agents.md) sẽ áp dụng, không có đầu vào hay đầu ra và giới hạn năm phút. Lệnh `run` trả về mã thoát của chương trình khi nó nằm trong khoảng 0 đến 255.

## Đổi khóa và tìm các bên sử dụng {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Hãy dùng số thật từ lịch sử. Một lần khôi phục tạo ra một phiên bản khác trong SSM. Dịch vụ không cung cấp việc hoán đổi có điều kiện nguyên tử giữa bước kiểm tra và bước ghi. Khi có sai lệch hoặc lỗi, hãy xem lịch sử trước khi lặp lại. Cập nhật tham số không tạo ra hay thu hồi thông tin đăng nhập ở nhà cung cấp bên ngoài.

Phần chẩn đoán so sánh các tham số hiện có với lần chạy gần nhất mà VaultCenter ghi nhận. Một khóa mới chỉ đến được chương trình ở lần khởi động tiếp theo. `doctor` thoát với 0 khi mọi thứ đã cập nhật, với 2 nếu có tên bị thiếu hoặc phiên bản cũ và với 1 nếu việc tra cứu thất bại.

## Chỉ chuyển các tham chiếu {#transportar-apenas-referencias}

Để tạo một `vault.toml` mới trong thư mục hiện tại, chạy `vaultcenter -w equipe -p editor manifest write`. Tệp kê khai bao gồm các môi trường đã đăng ký của dự án. Với dự án chỉ có một môi trường, tập tin có thể như sau.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Hãy xem xét mức độ nhạy cảm của các tên và đường dẫn trước khi chia sẻ tập tin. Nó không chứa giá trị, đường dẫn chạy cục bộ hay ủy quyền. Trên máy khác, hãy đăng ký không gian làm việc, vào thư mục của dự án và kiểm tra lại.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

Dòng thứ hai thay các liên kết cục bộ **của môi trường đó** bằng những liên kết có trong tập tin tại thời điểm này. Không lệnh nào tự động đọc tệp kê khai. Hãy xem lại tác vụ một lần nữa trước khi cho phép chạy.

## Tham chiếu lệnh {#referencia-de-comandos}

Các tùy chọn áp dụng cho mọi lệnh:

| Tùy chọn | Tác dụng |
| --- | --- |
| `-w`, `--workspace` | Chọn kho khóa. Khi không có, kho khóa cục bộ được dùng. Với AWS và bản trình diễn, việc chọn luôn phải tường minh. |
| `-p`, `--project` | Dự án đã đăng ký trong VaultCenter. |
| `-e`, `--env` | Môi trường của dự án. Mặc định là `dev`. |
| `--json` | Một dòng JSON cho mỗi kết quả, dành cho script. |

| Lệnh | Tác dụng |
| --- | --- |
| `demo` | Chuẩn bị bản trình diễn tách biệt, không truy cập AWS. |
| `profiles` | Liệt kê các hồ sơ AWS CLI cục bộ. |
| `login --profile P --region R [--sso]` | Mở phần xác thực của hồ sơ trong trình duyệt. |
| `identify --profile P --region R` | Kiểm tra tài khoản của hồ sơ qua STS. |
| `workspaces` | Liệt kê các kho khóa đã đăng ký. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Nối kho khóa của `-w` với một tài khoản, vùng và tiền tố, sau khi xác thực phiên. |
| `list` | Chỉ liệt kê siêu dữ liệu của các khóa. |
| `compare --confirm` | So sánh trong bộ nhớ tối đa 60 khóa đã liên kết và chỉ hiển thị các đường dẫn trùng. |
| `save CAMINHO [--expected-version N] [--stdin]` | Tạo một khóa hoặc ghi một phiên bản mới. Đọc giá trị mà không hiển thị lại. |
| `history CAMINHO` | Liệt kê các phiên bản, không kèm giá trị. |
| `restore CAMINHO --version N --expected-version M --confirm` | Sao chép một phiên bản cũ thành phiên bản mới. |
| `projects` | Liệt kê các dự án và liên kết. |
| `init` | Đăng ký thư mục hiện tại cho `-w`, `-p` và `-e`. |
| `bind NOME=/caminho... [--replace]` | Thêm các liên kết. Thay đổi sẽ thu hồi các ủy quyền của môi trường. |
| `unbind NOME...` | Gỡ liên kết cục bộ mà không xóa khóa. |
| `manifest write` / `manifest apply [--confirm]` | Ghi hoặc áp dụng `vault.toml` của thư mục hiện tại. |
| `scan` | Liệt kê các tập tin `.env` của thư mục hiện tại mà không mở chúng. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Hiển thị bản xem trước của việc nhập. Chỉ ghi khi có `--map` và `--apply`. |
| `doctor` | Chỉ ra các tên bị thiếu và phiên bản cũ. Thoát với 2 nếu còn việc tồn đọng. |
| `export ARQUIVO --confirm` | Ghi các giá trị dưới dạng văn bản thuần vào một tập tin mới, với quyền hạn chế. |
| `backup ARQUIVO` | Tạo một bản sao được mã hóa của tất cả các phiên bản trong kho khóa cục bộ. |
| `recover ARQUIVO` | Khôi phục một bản sao vào một kho khóa cục bộ trống. |
| `approve [--ttl-minutes N] -- COMANDO...` | Cho phép một lệnh cụ thể, từ 1 đến 1440 phút (mặc định 60). |
| `revoke -- COMANDO...` | Thu hồi ủy quyền của một lệnh cụ thể. |
| `run -- COMANDO...` | Chạy một tác vụ đã được cho phép. |
| `audit` | Hiển thị các sự kiện cục bộ, không kèm giá trị. |
| `request NOME` | Ghi một yêu cầu vào hoạt động cục bộ, không cấp quyền truy cập. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Khởi động máy chủ MCP qua stdio. Xem [Tác nhân và MCP](agents.md). |

Mỗi lệnh chấp nhận `--help` kèm mô tả đầy đủ của các tùy chọn.
