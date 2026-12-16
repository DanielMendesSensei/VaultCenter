---
title: Tác nhân và MCP
---

# VaultCenter cho tác nhân qua MCP

Máy chủ nói [MCP qua stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). Bạn cố định không gian làm việc, dự án, môi trường và, nếu cần, một tác vụ duy nhất trong cấu hình của máy khách. AI có thể yêu cầu thay đổi các liên kết. Việc phê duyệt diễn ra trong ứng dụng. Đừng bao giờ gửi thông tin đăng nhập qua cuộc trò chuyện.

[Luân chuyển](rotation.md) và [phiên STS](temporary-sessions.md) cần phê duyệt cục bộ ngoài MCP. Tác nhân không thể cấu hình lịch, cấp một phiên AWS hay nhận khóa quản trị. Một tác vụ đã được cho phép trước sẽ dùng phiên bản hiện hành ở lần chạy tiếp theo. Hãy xem xét chương trình và các phần phụ thuộc của nó trước khi cho phép quyền truy cập này.

## Dùng nhiều dự án cục bộ với một cấu hình {#usar-varios-projetos-locais-com-uma-configuracao}

Nếu máy khách khởi động tiến trình MCP trong thư mục của dự án, hãy đăng ký một máy chủ với `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Chế độ này chỉ dùng kho khóa cục bộ, ở môi trường `dev`, không chạy lệnh. Máy chủ từ chối `-w`, `-p`, môi trường khác và các tác vụ đặt sau `--`.

Hãy cất bản đồ trong một thư mục riêng tư nằm ngoài các kho mã nguồn. Trên Unix, tập tin phải thuộc về người dùng của bạn, có quyền `0600` và là một tập tin thường, không phải liên kết. Dùng đường dẫn tuyệt đối chuẩn tắc, như kết quả của `pwd -P`, và một định danh duy nhất cho mỗi thư mục. Chỉ đưa vào các thư mục gốc mà bạn muốn cho phép. Giới hạn của tập tin là 1 MiB.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

Với các máy khách có phần `mcpServers`, cấu hình trông như sau.

```json
{
  "mcpServers": {
    "vaultcenter": {
      "command": "/opt/tools/vaultcenter",
      "args": ["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json"]
    }
  }
}
```

Tiến trình chọn thư mục gốc cụ thể nhất khi khởi động. Trong ví dụ, `editor/api/src` dùng `editor-api`, `editor/docs` dùng `editor` và `editor-old` nằm ngoài bản đồ. Khi không có mục khớp, MCP kết nối với danh sách công cụ trống, không mở danh mục. Không có tập tin nào bên trong kho mã nguồn chọn được phạm vi. Tác nhân không thể thay đổi nó bằng đối số. Một mục đăng ký có cùng danh tính ở thư mục khác sẽ làm ngắt kết nối.

Mặc định, mỗi mục bao gồm cả các thư mục con của nó. Dùng `"exact": true` cho các thư mục gom các dự án độc lập. Trong ví dụ, `site` được cho phép còn `site/cliente` không có công cụ nào, dù bản đồ có một thư mục gốc rộng hơn. Một mục tường minh nằm sâu hơn vẫn có hiệu lực. Nếu một thư mục bị xóa, các tuyến khác vẫn khả dụng. Hãy xóa mục cũ để đường dẫn đó không được dùng lại.

Trước lần đăng ký đầu tiên, bốn loại yêu cầu của hàng đợi, việc tra cứu biên nhận và phần xem xét cục bộ đều khả dụng. Hãy kiểm tra trong ứng dụng việc tạo dự án, thư mục và liên kết đầu tiên. Khi phê duyệt, ứng dụng ghi dự án và các liên kết cùng lúc. Từ chối hoặc để hết hạn thì thư mục vẫn chưa được đăng ký. Sau khi phê duyệt, phiên gốc vẫn tra cứu được biên nhận. Hãy kết nối lại để làm việc với các liên kết mới.

Phạm vi theo thư mục của tiến trình lúc khởi động. Khi đổi dự án hoặc sửa bản đồ, hãy kết thúc tiến trình và kết nối lại. Nếu máy khách luôn khởi động ở một thư mục cố định hoặc dùng lại cùng một tiến trình cho nhiều dự án, hãy dùng bộ chọn cục bộ hoặc cấu hình một máy chủ tường minh cho từng dự án.

### Chọn dự án ở mỗi yêu cầu trên Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

Với máy khách không có thư mục làm việc đáng tin cậy, chẳng hạn Claude Desktop, hãy dùng các đối số sau thay cho các đối số trước.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Bộ chọn bỏ qua thư mục hiện tại. Với mỗi yêu cầu tạo, đăng ký khóa, nhập hoặc liên kết, VaultCenter mở một danh sách dự án cục bộ qua `/usr/bin/zenity`. Hãy kiểm tra dự án và thư mục. Chọn đích chỉ đưa yêu cầu vào hàng đợi. Việc phê duyệt vẫn diễn ra trong ứng dụng. Hủy, để cửa sổ mở quá 45 giây hoặc thử khi không có giao diện đồ họa đều làm yêu cầu bị dừng.

Máy khách nhận định danh, trạng thái và thời hạn. Thẻ cũng hiển thị số lượng sau khi phê duyệt. Bản đồ và các liên kết không nằm trong phản hồi. Việc tra cứu chỉ chấp nhận 50 định danh gần nhất do chính kết nối đó phát ra. Kết nối lại sẽ chấm dứt việc tra cứu này. Chế độ này không có chẩn đoán chung, yêu cầu quyền truy cập riêng lẻ hay chạy tác vụ.

## MCP App và xem xét theo nhóm {#widget-e-revisao-em-lote}

Từ phiên bản 0.5.0, VaultCenter có một [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) trong máy chủ cục bộ: một thẻ xem xét xuất hiện ngay trong cuộc trò chuyện. Ở các phiên bản trước nó được gọi là widget. Tài nguyên `ui://vaultcenter/review.html` dùng giao thức MCP Apps và chấp nhận cầu nối widget của OpenAI, nên cùng một thẻ dùng được cho Claude và Codex. Nó hoạt động không cần máy chủ HTTP, đường hầm hay tài khoản đám mây. Việc hiển thị phụ thuộc vào máy khách và phiên bản: trong terminal, yêu cầu hiện ra dưới dạng văn bản. Cấu hình cục bộ qua `stdio` phải nằm trên máy có kho khóa. Nó không kết nối một cuộc trò chuyện từ xa với máy tính.

Thẻ dùng màu sắc, phông chữ và biểu tượng của ứng dụng và theo giao diện sáng hoặc tối của máy khách. Thẻ hiển thị trạng thái yêu cầu, thời hạn và số lượng đã phê duyệt, không bao giờ hiển thị tên biến, đường dẫn hay giá trị.

![Thẻ MCP App với một yêu cầu giả đang chờ và nút Xem xét trên máy này](../assets/images/review-widget.png)

1. Yêu cầu nhập theo dự án hoặc liên kết một tham chiếu có sẵn. Yêu cầu hết hạn sau 15 phút. Hãy chỉ cho AI dùng VaultCenter và dặn đừng mở tập tin hay hiển thị nội dung của nó.
2. Trên thẻ, nhấp **Xem xét trên máy này**. Nếu máy khách chỉ hiển thị văn bản, hãy nhờ gọi `vaultcenter_review` với định danh của yêu cầu hoặc mở **Kho khóa cục bộ → Yêu cầu của AI → Xem lại cả nhóm**. Mở khóa kho trong cửa sổ gốc. Kiểm tra dự án được làm nổi bật và các yêu cầu khác đi kèm.
3. Phần xem xét gom tối đa 20 dự án cục bộ khác nhau ở `dev`. Với mỗi lần nhập, ứng dụng thử tập tin `.env` ở thư mục gốc và, nếu không có, một tập tin duy nhất có đuôi `.env`. Nếu còn nghi ngờ, hãy chọn tập tin trong ứng dụng. Dùng **Chọn đề xuất** và kiểm tra các tên. Một liên kết có tham chiếu tường minh đòi hỏi bạn đánh dấu hộp của dự án hoặc của biến. Để chọn một tham chiếu khác hoặc tìm các khóa giống nhau trong kho, hãy dùng phần xem xét riêng lẻ.
4. Nhấp **Đánh giá**, kiểm tra các dự án sẽ bị loại ra, các tập tin và đích đến. Đánh dấu xác nhận, nhập mật khẩu cục bộ và chọn **Duyệt cả nhóm**. Kiểm tra hộp thoại của hệ thống. Thao tác dừng ở lần ghi lỗi đầu tiên và giữ nguyên những gì đã được phê duyệt. Các yêu cầu ngoài lựa chọn vẫn ở trong hàng đợi cho đến khi được xử lý hoặc hết hạn.
5. Làm mới thẻ để tra cứu yêu cầu đó. Công cụ `vaultcenter_review_status` chỉ trả về định danh, trạng thái, thời hạn và số lượng đã phê duyệt. Việc tra cứu chung `vaultcenter_request_status` của một dự án cố định cũng có thể trả về tên và tham chiếu đã phê duyệt. Không công cụ nào trong số đó cung cấp giá trị hay cho phép lệnh.

![Phần xem xét trong ứng dụng với một trong ba dự án giả được chọn](../assets/images/review-batch.png)

### Cài đặt trên các máy khách cục bộ {#instalar-nos-clientes-locais}

- **Codex và Claude Code** có thể dùng bản đồ theo thư mục mô tả ở trên. Hãy khởi động lại tiến trình MCP sau khi cập nhật các tệp nhị phân. Để mở tự động, hãy cài `vaultcenter` và `vaultcenter-desktop` cùng phiên bản trong cùng một thư mục đáng tin cậy.
- **Claude Desktop** hiển thị thẻ với cấu hình `mcpServers` và bộ chọn Linux ở trên. Trên Linux, tập tin là `~/.config/Claude/claude_desktop_config.json`. Nó có thể chứa bí mật của các máy chủ khác, vì vậy hãy tự sửa và đừng dán nội dung vào cuộc trò chuyện. Nếu máy khách khởi động lại kết nối, hãy theo dõi các yêu cầu trước đó ngay trong VaultCenter.
- **ChatGPT Desktop và Codex** hỗ trợ [plugin cục bộ](https://developers.openai.com/plugins/deploy/desktop-only) dùng gói `vaultcenter-widget` ở trang phiên bản, gói này mang MCP App dưới dạng plugin. Plugin hỏi dự án qua Zenity ở mỗi yêu cầu. Hãy tạo bản đồ trước ở `~/.config/vaultcenter/projects.json` với quyền `0600` và kiểm tra gói bằng `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Mở lại máy khách và kiểm tra plugin đã được bật. Nếu đã có một máy chủ theo thư mục, hãy chọn chỉ một máy chủ để gửi mỗi yêu cầu. Gói chứa các tệp nhị phân và cấu hình công khai của plugin. Hãy giữ bản đồ riêng tư bên ngoài gói. Cài gói mới ở mỗi phiên bản. Để tạo gói từ mã nguồn, hãy biên dịch hai tệp thực thi theo [hướng dẫn biên dịch](install.md#compilar) và chạy `bash scripts/package-widget.sh` với một thư mục mới, nằm ngoài kho mã nguồn.

## Kết nối một dự án cục bộ {#conectar-um-projeto-local}

Đăng ký dự án và môi trường trong ứng dụng hoặc chạy `vaultcenter -p editor -e dev init` trong thư mục của dự án. Cấu hình máy khách MCP với đường dẫn tuyệt đối của tệp nhị phân đã cài. Ví dụ dùng kho khóa cục bộ mặc định, không có quyền truy cập vào tác vụ nào.

```json
{
  "mcpServers": {
    "vaultcenter-editor": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-p", "editor", "-e", "dev", "mcp"]
    }
  }
}
```

Dùng cùng người dùng và thư mục dữ liệu với ứng dụng. Với không gian làm việc AWS đã đăng ký, hãy thêm `"-w", "equipe"` trước `"-p"`. Tạo một cấu hình cho mỗi dự án và môi trường.

## Phê duyệt một yêu cầu {#aprovar-um-pedido}

Ví dụ, hãy nhờ AI tạo `JWT_SECRET` qua VaultCenter và chờ bạn phê duyệt. Với thông tin đăng nhập do dịch vụ khác cấp, hãy nhờ nó yêu cầu đăng ký biến theo tên.

1. AI nhận một định danh, trạng thái yêu cầu và thời hạn tính bằng giây Unix. Yêu cầu có thể đến khi ứng dụng đang đóng.
2. Mở không gian làm việc tương ứng trong ứng dụng, vào **Yêu cầu của AI** và kiểm tra hành động, dự án, thư mục, môi trường và các liên kết. Để từ chối, dùng **Từ chối**.
3. Để lưu một thông tin đăng nhập bên ngoài, hãy nhập giá trị vào ô được bảo vệ của ứng dụng. Để nhập, chọn một tập tin trong dự án và chọn các biến trong phần xem trước. Để liên kết, chọn một khóa có sẵn hoặc kiểm tra tham chiếu được đề xuất.
4. Xem lại đích đến và xác nhận phê duyệt bằng mật khẩu và hộp thoại của hệ thống. AI có thể tra cứu biên nhận theo định danh. Chỉ việc tra cứu một yêu cầu đã được phê duyệt trong phiên của dự án cố định mới bao gồm tên và đường dẫn của các liên kết được cho phép.

| Công cụ | Đầu vào ví dụ | Hiệu quả sau khi phê duyệt |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Tạo 32 byte ngẫu nhiên trong VaultCenter, lưu thành 64 ký tự thập lục phân và liên kết biến. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Lưu và liên kết giá trị do bạn nhập trong ứng dụng. |
| `vaultcenter_import` | `{}` | Nhập và liên kết phần lựa chọn đã thực hiện trong ứng dụng. Tác nhân không cung cấp đường dẫn tập tin cũng không nhận phần xem trước. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Liên kết một khóa của cùng không gian làm việc. AI có thể đề xuất một tham chiếu đã biết, ví dụ `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Tra cứu yêu cầu trong cùng không gian làm việc, dự án và môi trường. Không phê duyệt hay gia hạn yêu cầu. |

Để tạo, lưu hoặc liên kết một khóa, hãy chọn một tên biến chưa dùng trong môi trường. Việc nhập giữ nguyên các liên kết hiện có và cho phép dùng lại các tham chiếu có cùng giá trị. Trong kho khóa cục bộ, phần xem trước so sánh tối đa 60 khóa để gợi ý các mục trùng. Trong không gian làm việc AWS, phần xem trước không duyệt qua kho để tìm giá trị giống nhau.

Ở màn hình dưới đây, biến đầu tiên dùng lại một khóa có sẵn, biến thứ hai tạo một khóa và biến thứ ba bị loại khỏi lần nhập. Máy khách MCP chỉ nhận hai liên kết đã chọn sau khi phê duyệt.

![Phần xem trước việc nhập trong ứng dụng với một dự án giả và các giá trị được ẩn](../assets/images/pedidos-da-ia.png)

Yêu cầu có thể ở trạng thái đang chờ (`pending`), đang xử lý (`processing`), đã phê duyệt (`approved`), bị từ chối (`rejected`), hết hạn (`expired`), lỗi thời (`stale`) hoặc thất bại (`failed`). Các yêu cầu đang chờ hết hạn sau 15 phút. Giới hạn là 50 yêu cầu đang mở cho mỗi không gian làm việc. Biên nhận khả dụng tối đa 24 giờ sau khi tạo. Nếu thất bại, hãy kiểm tra kho trước khi lặp lại thao tác.

Thay đổi liên kết sẽ thu hồi các ủy quyền lệnh trong môi trường đó. Hãy khởi động lại máy chủ MCP để làm việc với bản điều chỉnh mới. Phiên trước vẫn có thể tra cứu biên nhận theo định danh. Các yêu cầu không cho phép đọc giá trị, phê duyệt, liệt kê khóa, chọn tập tin hay ghi các giá trị nhận qua giao thức.

## Thử với dữ liệu giả {#testar-com-dados-ficticios}

Cài [CLI](cli.md), chạy `vaultcenter demo` một lần và đăng ký một máy chủ cục bộ trong máy khách MCP. Ví dụ dưới đây dùng định dạng của các máy khách có phần `mcpServers`. Dùng đường dẫn tuyệt đối của bản cài đặt đáng tin cậy của tệp nhị phân.

```json
{
  "mcpServers": {
    "vaultcenter-demo": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-w", "demo", "-p", "transcritor", "-e", "dev", "mcp", "--", "simular"]
    }
  }
}
```

Nhờ tác nhân gọi `vaultcenter_status`. Bản trình diễn bắt đầu với một biến. Chạy `vaultcenter -w demo save /demo/shared/openai --expected-version 1` trong một hồ sơ trình diễn mới để mô phỏng một lần đổi khóa. Lần chẩn đoán kế tiếp sẽ nhận ra tham chiếu lỗi thời. `vaultcenter_run` cập nhật phiên bản tổng hợp. Năm công cụ của hàng đợi phê duyệt chỉ xuất hiện ở các không gian làm việc cục bộ hoặc AWS.

## Các công cụ khác {#outras-ferramentas}

| Công cụ | Đầu vào | Hiệu quả |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Trả về `ok`, số lượng và tên các biến bị thiếu hoặc lỗi thời. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Ghi một yêu cầu theo tên vào hoạt động cục bộ. Không cấp quyền truy cập và không gửi tin nhắn. |
| `vaultcenter_run` | `{}` | Chỉ xuất hiện khi cấu hình có một tác vụ cố định. Trả về thành công hoặc thất bại, không kèm đầu ra của tiến trình. |

Dùng các định danh như `MODEL_KEY` trong yêu cầu. Công cụ cũ `vaultcenter_request_access` chỉ tạo một bản ghi trong hoạt động. Để yêu cầu một thay đổi có phê duyệt trong ứng dụng, hãy dùng các công cụ của hàng đợi.

## Gắn một tác vụ {#vincular-uma-tarefa}

Chọn một chương trình có thời gian chạy giới hạn, không có đầu vào tương tác. Kiểm tra kho mã nguồn, tệp thực thi, các script và các phần phụ thuộc. Lệnh nhận các giá trị trong môi trường, cũng như mọi tiến trình con thừa hưởng chúng. Nó vẫn có thể truy cập tập tin và mạng theo quyền của hệ điều hành.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Sau đó dùng cùng các đối số trong cấu hình máy chủ.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

Ở mỗi lần chạy, phần lõi kiểm tra bản điều chỉnh của dự án, danh tính thư mục, tệp thực thi và SHA-256 của nó, các đối số, các biến và thời hạn. Phê duyệt có hiệu lực 60 phút theo mặc định. Đặt một khoảng từ 1 đến 1440 bằng `approve --ttl-minutes 15 -- ...`. Việc khóa cửa sổ không hủy một ủy quyền đang có hiệu lực. Máy chủ cố định bản điều chỉnh khi khởi động. Nếu các liên kết thay đổi, hãy khởi động lại MCP và xem lại các quyền.

Tiến trình khởi động với môi trường sạch, chỉ có các biến được cho phép và, trên Unix, một `PATH` cố định. Chế độ tác nhân từ chối các biến điều khiển, loại bỏ ba luồng của tiến trình và giới hạn thời gian chạy ở năm phút. Tác nhân chỉ nhận kết quả. Thao tác được ghi vào danh mục cục bộ.

Để ngăn các lần chạy mới, hãy chạy `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Thu hồi không kết thúc một tiến trình đã nhận các biến. Thay đổi liên kết cũng làm vô hiệu các phê duyệt trước đó.

## Ranh giới tin cậy {#fronteira-de-confianca}

- Cấu hình máy chủ ở một vị trí do chủ sở hữu kiểm soát, nằm ngoài các kho mã nguồn của bên thứ ba. Dùng một tiến trình cho mỗi môi trường và một danh tính AWS với quyền truy cập tối thiểu.
- Nếu tác nhân cũng có quyền truy cập không hạn chế vào terminal, hồ sơ AWS hoặc các tập tin của người dùng, nó có thể hành động ngoài các giới hạn của giao thức. Hãy cô lập tác nhân khỏi người dùng giữ thông tin đăng nhập mỗi khi đó là rủi ro.
- Chỉ dùng `vaultcenter_run` với các tác vụ đáng tin cậy. Máy chủ xử lý từng yêu cầu một và chờ tác vụ kết thúc hoặc đến giới hạn năm phút.
- Giao tiếp dùng một thông điệp JSON-RPC trên mỗi dòng, giới hạn 64 KiB cho mỗi thông điệp nhận được. Máy khách bắt đầu bằng `initialize` và `notifications/initialized`. Máy chủ không mở cổng mạng.
