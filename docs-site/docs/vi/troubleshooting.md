# Khắc phục sự cố

Các sự cố thường gặp, ý nghĩa của chúng và cách xử lý. Nếu trường hợp của bạn không có ở đây, hãy mở một [issue trên GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) với dữ liệu giả. Với các lỗi bảo mật, hãy dùng [kênh riêng tư](security.md#comunicar-problemas).

## Vòng chìa khóa không khả dụng {#chaveiro-indisponivel}

Kho khóa cục bộ lưu khóa mã hóa trong vòng chìa khóa hệ thống. Trên Linux, điều này cần một phiên đồ họa có Secret Service, chẳng hạn GNOME Keyring.

1. Kiểm tra bạn đã đăng nhập qua phiên đồ họa, không chỉ qua SSH.
2. Mở khóa vòng chìa khóa và thử lại.
3. Nếu mục trong vòng chìa khóa đã biến mất, đừng xóa danh mục hay cài lại ứng dụng: việc đó không khôi phục được khóa. Hãy giữ nguyên thư mục cũ và khôi phục một bản sao lưu trên một bản cài đặt riêng, như [hướng dẫn về kho khóa cục bộ](local-vault.md#recuperar-em-outro-computador) trình bày.

## Ứng dụng không mở: phiên bản glibc {#o-app-nao-abre-versao-da-glibc}

Các bản dựng đã phát hành yêu cầu glibc 2.39 trở lên. Các bản phân phối cũ hơn hiển thị lỗi có `GLIBC_2.39 not found`. Hãy nâng cấp bản phân phối hoặc [biên dịch từ mã nguồn](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Các gói RPM và DEB đặt CLI ở `/usr/lib/vaultcenter/bin`, nằm ngoài `PATH`. Hãy tạo một liên kết trong `~/.local/bin`, như phần [cài đặt](install.md#instalar) hướng dẫn.

## Tác nhân không thấy các công cụ của VaultCenter {#o-agente-nao-ve-as-ferramentas}

Với bản đồ dự án riêng tư, máy chủ MCP chỉ cung cấp công cụ khi tiến trình bắt đầu bên trong một thư mục đã đăng ký. Ngoài bản đồ, nó không có công cụ nào, và đó là chủ ý.

- Kiểm tra máy khách đã mở phiên trong thư mục của dự án.
- Kiểm tra thư mục có trong `~/.config/vaultcenter/projects.json`.
- Sau khi đổi các liên kết, hãy khởi động lại phiên MCP. Phiên cũ vẫn giữ bản điều chỉnh trước đó.

Chi tiết nằm ở [Tác nhân và MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## Yêu cầu của AI biến mất {#o-pedido-da-ia-sumiu}

Các yêu cầu đang chờ hết hạn sau 15 phút. Hãy yêu cầu lại tác nhân và mở **Yêu cầu của AI** ở kho khóa tương ứng. Nếu thẻ xem xét không xuất hiện trong cuộc trò chuyện, hãy dùng **Kho khóa cục bộ → Yêu cầu của AI → Xem xét cả nhóm**.

## Thẻ xuất hiện mà không có nút {#o-cartao-aparece-sem-botoes}

Ở các phiên bản 0.6.0 và 0.7.0, thẻ MCP App đứng yên ở "Review in VaultCenter", không có **Xem xét trên máy này**. Máy khách chặn script của thẻ vì mã băm của nó trong chính sách bảo mật (CSP) của thẻ đã lỗi thời ở các phiên bản đó. Phiên bản 0.7.1 sửa lỗi này: hãy cập nhật VaultCenter và khởi động lại máy khách AI. Cho đến khi cập nhật, yêu cầu vẫn còn hiệu lực: hãy mở **Kho khóa cục bộ → Yêu cầu của AI** trong ứng dụng và phê duyệt ở đó.

## Bộ chọn dự án không xuất hiện {#o-seletor-de-projeto-nao-aparece}

Chế độ `--choose-project`, dùng cho các máy khách không có thư mục cố định như Claude Desktop, mở bộ chọn qua Zenity. Hãy cài Zenity và kiểm tra máy khách đang chạy trong phiên đồ họa của bạn.

## `doctor` kết thúc với mã 2 {#doctor-termina-com-codigo-2}

Phần chẩn đoán dùng ba mã thoát:

| Mã | Ý nghĩa |
| --- | --- |
| `0` | Mọi thứ đã cập nhật. |
| `2` | Thiếu một tên nào đó hoặc một chương trình đã chạy với phiên bản cũ. Hãy khởi động lại chương trình hoặc kiểm tra các liên kết. |
| `1` | Việc tra cứu thất bại, ví dụ do phiên AWS hết hạn. |

## Việc chạy bị từ chối {#a-execucao-foi-recusada}

Một ủy quyền mất hiệu lực khi thư mục, một liên kết hoặc tệp thực thi thay đổi. Phần lõi so sánh SHA-256 của tệp thực thi ở mỗi lần chạy, vì vậy một bản cập nhật của chương trình cũng cần phê duyệt lại. Hãy xem lại lệnh và ủy quyền lần nữa.

Ngoài một terminal tương tác, việc chạy diễn ra ở chế độ hạn chế: không có đầu vào và không có đầu ra, với giới hạn năm phút.

## Phiên AWS đã hết hạn {#a-sessao-aws-expirou}

Hãy làm mới đăng nhập của hồ sơ bằng `aws sso login --profile <perfil>` hoặc `aws login --profile <perfil>` rồi thử lại. Các hồ sơ phụ thuộc vào `credential_process` không được hỗ trợ, các vùng của Trung Quốc cũng vậy. Xem [AWS Parameter Store](aws.md#perfis).

## Việc nhập từ chối một giá trị {#a-importacao-recusou-um-valor}

Việc nhập không thay thế một giá trị khác đã được lưu ở đích. Hãy chọn đường dẫn khác hoặc kiểm tra xem cái nào trong hai giá trị là đúng trước khi ghi một phiên bản mới. Nếu một lỗi mạng làm gián đoạn nhiều lần tạo trên AWS, hãy kiểm tra `list` và `audit` trước khi lặp lại.

## Một bản dịch có vẻ sai {#uma-traducao-parece-errada}

Các bản dịch của ứng dụng và của tài liệu này được thực hiện bằng AI và chưa được người bản ngữ rà soát. Trong các hộp thoại của ứng dụng, nút **English** hiển thị văn bản tham chiếu. Trước khi phê duyệt bất cứ điều gì, hãy kiểm tra thư mục, môi trường, hành động và đích đến. Các chỉnh sửa luôn được hoan nghênh; xem [Ngôn ngữ](languages.md#como-contribuir).
