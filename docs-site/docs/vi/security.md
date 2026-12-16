---
title: Bảo mật
---

# Bảo mật của VaultCenter

VaultCenter chưa có chứng nhận bảo mật độc lập. Hãy thử việc khôi phục với dữ liệu giả trước khi tin tưởng vào kho khóa. Với AWS tùy chọn, hãy dùng một danh tính phát triển có đặc quyền tối thiểu và tách riêng tài khoản, môi trường và nhóm.

## Ranh giới tin cậy {#limites-de-confianca}

- Hãy dùng người dùng hệ thống riêng của bạn, khóa màn hình, mã hóa ổ đĩa và một phiên AWS tạm thời. Tránh tài khoản gốc. Ứng dụng tin cậy hệ điều hành, các tệp nhị phân đã cài, các hồ sơ AWS và tính toàn vẹn của thư mục các dự án.
- Giao diện và terminal dùng chung một bộ xác minh Argon2id với salt ngẫu nhiên và mật khẩu dài ít nhất 12 ký tự. Cửa sổ tự khóa sau năm phút không hoạt động và giới hạn số lần nhập sai. CLI đòi xác thực tương tác cho các thao tác ghi, phê duyệt, so sánh và xuất. Siêu dữ liệu, các yêu cầu truy cập và các lần chạy đã được ủy quyền vẫn khả dụng. Việc khóa cửa sổ không thu hồi các quyền này.
- Trong [kho khóa cục bộ](local-vault.md), hệ thống giữ khóa mã hóa. Một ứng dụng khác có cùng quyền của người dùng có thể truy cập vòng chìa khóa, các tập tin hoặc phiên AWS. Với các tác nhân không đáng tin cậy, hãy tách người dùng và thông tin đăng nhập và hạn chế quyền truy cập hệ thống tập tin. Giao thức MCP và môi trường rút gọn của tiến trình không phải là một sandbox.
- Danh mục chứa siêu dữ liệu có thể nhạy cảm, kể cả các đối số chính xác của các tác vụ. Đừng bao giờ đặt token, mật khẩu hay giá trị môi trường vào tên, đường dẫn hoặc đối số. Hãy bảo vệ cả các bản sao dự phòng và tệp kê khai.
- Máy chủ MCP chỉ có thể chạy một tác vụ cố định đã được phê duyệt trước. Nếu tác nhân có quyền truy cập độc lập vào terminal, hồ sơ AWS hoặc các tập tin của người dùng, các quyền truy cập đó vẫn còn ngoài MCP.
- Trên Linux, [trình khởi chạy chương trình cục bộ tùy chọn](local-apps.md) có các phê duyệt riêng, mặc định 24 giờ hoặc đến khi bị thu hồi theo lựa chọn tường minh của chủ sở hữu. Chúng không bật công cụ MCP nào. Một tiến trình của cùng tài khoản có thể gọi một hồ sơ đã được phê duyệt. Các bộ điều hợp nhận đối số phải xác thực chúng trước khi khởi chạy ứng dụng. Các tập tin được ghim được kiểm tra theo đường dẫn và mã băm trước khi chạy, không đảm bảo bất biến giữa lúc kiểm tra và lúc trình thông dịch mở chúng.
- Mỗi ủy quyền xác định kho khóa, bản điều chỉnh của dự án, môi trường, các liên kết, thư mục, chương trình, SHA-256 của nó và các đối số. Phần lõi loại bỏ các xác nhận bị sửa đổi, bị lặp lại hoặc quá năm phút. Các quyền kéo dài từ 1 đến 1440 phút, mặc định là 60. Đổi một khóa giữ nguyên liên kết và cho phép tác vụ đọc phiên bản mới ở lần chạy tiếp theo. Đổi thư mục hoặc các liên kết làm mất hiệu lực phê duyệt.
- Việc kiểm tra tệp thực thi không bao quát mọi thứ nó nạp vào. Hãy xem lại các script, mã của dự án, thư viện và phần phụ thuộc. Chương trình và các tiến trình con của nó có thể truyền các giá trị đi. Thu hồi một tác vụ chặn các lần chạy mới, nhưng không lấy lại các giá trị đã trao. Trên Linux, các tệp nhị phân ELF được khởi chạy qua bộ mô tả đã kiểm tra. Các script vẫn phụ thuộc vào tính toàn vẹn của đường dẫn.
- Bản trình diễn khả dụng trước khi mở khóa. Đừng dùng tên hay dữ liệu riêng tư khác trong đó.

## Luân chuyển và phiên tạm thời {#rotacao-e-sessoes-temporarias}

[Luân chuyển](rotation.md) vẫn tiếp tục khi cửa sổ bị khóa, nếu có ủy quyền và quyền truy cập vòng chìa khóa. Kho khóa xác thực chính sách, phiên bản và, với các bí mật nội bộ, tập hợp liên kết đã được phê duyệt. Một cái tên đủ điều kiện không chứng minh rằng ứng dụng chấp nhận việc đổi khóa. Hãy lên kế hoạch khởi động lại mọi bên sử dụng. Tuổi cục bộ được tính từ lần ghi gần nhất trong kho khóa, có thể muộn hơn thời điểm cấp ban đầu.

Tích hợp OpenAI tùy chọn lưu một thông tin đăng nhập quản trị đã mã hóa, nằm ngoài các phiên bản của dự án và bản sao lưu di động. Thông tin này có thể cấp quyền truy cập rộng vào tổ chức. Hãy dùng đặc quyền nhỏ nhất có thể và ưu tiên các danh tính tạm thời khi có thể. Các phiên bản được cấp cho ứng dụng đi vào bản sao lưu. Các bản ghi thành công là cục bộ và cho biết đầu ra của một lệnh theo từng dự án và môi trường. Chúng không chứng minh việc dùng đúng từng quyền hay việc chuyển các tiến trình độc lập. Các lỗi có kết quả từ xa không chắc chắn đòi hỏi đối soát ở nhà cung cấp.

[Phiên AWS tạm thời](temporary-sessions.md) thừa hưởng quyền của danh tính trong IAM. Tiền tố của Parameter Store không giới hạn phiên được trao cho chương trình. Tiến trình và các tiến trình con cháu có thể sao chép thông tin đăng nhập cho đến khi hết hạn. Hãy dùng một vai trò riêng cho tác vụ và xem xét tệp thực thi, mã được nạp và các đối số.

## Sao lưu tự động tùy chọn {#backup-automatico-opcional}

Khi kích hoạt [chuỗi sao lưu lên S3](s3-backup.md), bạn cho phép một tiến trình cục bộ đọc và mã hóa nội dung của toàn bộ kho khóa, kể cả các phiên bản trước, chừng nào vòng chìa khóa còn khả dụng. Ủy quyền độc lập với MCP và còn hiệu lực cho đến khi bị thu hồi. Một chương trình có quyền truy cập vòng chìa khóa và các tập tin của người dùng có thể lấy được khóa dẫn xuất của chuỗi.

Việc gửi dùng một thông tin đăng nhập IAM riêng, được lưu trong Secret Service. Chỉ cấp quyền ghi vào đối tượng đích và giữ bucket ở chế độ riêng tư và có quản lý phiên bản. Mỗi lần gửi kiểm tra tài khoản và chủ thể qua STS, chủ sở hữu bucket, checksum của tập tin và phiên bản mà S3 trả về. Ai có được thông tin đăng nhập dùng để gửi có thể ghi các phiên bản mới và gây ra chi phí. Hãy kiểm tra các bản sao lưu định kỳ và vô hiệu hóa thông tin đăng nhập trong IAM khi ngừng dùng bản cài đặt.

## Yêu cầu của AI {#pedidos-da-ia}

[MCP](agents.md) chấp nhận các yêu cầu tạo, đăng ký, nhập và liên kết cho dự án và môi trường đã cấu hình. Không công cụ nào nhận một giá trị bí mật hay một tập tin làm đầu vào. Máy khách có thể đề xuất một tham chiếu trong kho khóa. Hãy coi các yêu cầu là đề xuất có nguồn gốc chưa được xác minh. Hãy kiểm tra từng đích đến trong cửa sổ gốc, kể cả khi bạn nhận ra tên biến.

- Hàng đợi lưu siêu dữ liệu trong SQLite, gồm định danh, thư mục, bản điều chỉnh, thời hạn, thao tác và tham chiếu được đề xuất. Việc tra cứu qua MCP đòi hỏi định danh và cùng kho khóa, dự án và môi trường. Biên nhận phê duyệt chỉ gồm các liên kết đã chọn. Các mục không còn khả dụng sau 24 giờ và được dọn ở lần truy cập hàng đợi tiếp theo. Hoạt động có thời hạn lưu giữ riêng.
- Bản xem trước nhập riêng lẻ và việc phê duyệt đòi hỏi mở khóa, mật khẩu và xác nhận gốc. Phần lõi kiểm tra danh tính thư mục và bản điều chỉnh trước khi ghi. Từ chối hoặc hủy xác nhận không tạo khóa. Khi hủy, yêu cầu vẫn ở trạng thái chờ cho đến khi bị từ chối, được phê duyệt hoặc hết hạn.
- Một lần nhập đòi hỏi một tập tin nằm trong dự án. Ứng dụng kiểm tra trong bộ nhớ xem tập tin có thay đổi kể từ bản xem trước hay không. Khi cho phép bản xem trước riêng lẻ cục bộ, bạn cho phép so sánh với tối đa 60 khóa. Bản xem trước trên AWS chỉ so sánh các giá trị của tập tin. Khi nhập, ứng dụng kiểm tra xung đột ở các đường dẫn đã chọn và xác minh các giá trị mới sau khi ghi.
- Thẻ MCP Apps nhận định danh của yêu cầu, trạng thái, thời hạn và, sau khi phê duyệt, số lượng. Máy chủ xác thực phiên và đích đến trước khi báo hiệu cho cửa sổ. Tín hiệu cục bộ chỉ chứa một UUID, hết hạn sau một phút và không bao giờ mở khóa ứng dụng. Cửa sổ kiểm tra lại hàng đợi. Hãy coi mọi yêu cầu bất ngờ là không đáng tin cậy.
- Với nhóm, cửa sổ đã mở khóa có thể đọc các tập tin của những dự án có trong phần xem xét để hiển thị tên và đích đến. Phần lõi tính các đề xuất cục bộ, không so sánh các giá trị với kho khóa. Việc xác nhận đòi hỏi mật khẩu và hộp thoại của hệ thống cho toàn bộ lựa chọn. Chấp nhận tối đa 20 dự án cục bộ khác nhau trong môi trường `dev`. Hãy xem lại mọi dòng, kể cả các dòng của những yêu cầu đang chờ khác. Việc phân loại theo tên có thể sai và không thay thế việc xem xét của con người.
- Các định danh của bản xem trước theo nhóm là tạm thời và chỉ dùng một lần. Lựa chọn chỉ có thể chứa các đích đến được đề xuất trong bản xem trước. Phần lõi kiểm tra lại các yêu cầu, tập tin và phiên bản trước khi ghi. Một lỗi trong lúc ghi có thể để lại các dự án trước đó đã được phê duyệt. Các thao tác còn lại sẽ dừng. Hãy kiểm tra kết quả theo từng dự án và các khóa đã tạo trước khi thử lại.
- Yêu cầu không thay thế khóa và không chuyển hướng liên kết. Để tránh truy cập gián tiếp, VaultCenter không cho tạo qua quy trình này một đường dẫn còn thiếu mà các dự án trong danh mục đã tham chiếu. Nó không biết các bên sử dụng nằm ngoài danh mục. Một liên kết đã được ủy quyền có thể trao khóa cho dự án ở lần chạy được ủy quyền tiếp theo.
- Yêu cầu hết hạn sau 15 phút nếu đang chờ. Một thao tác đã bắt đầu có thể kết thúc sau thời hạn. Sau một sự gián đoạn, ứng dụng không tự lặp lại các lần ghi. Hãy kiểm tra kho khóa và các liên kết trước khi đưa ra yêu cầu khác.

## Thao tác với giá trị thật {#operacoes-com-valores-reais}

- Kho khóa cục bộ không gọi AWS. Mỗi không gian làm việc AWS gắn với hồ sơ, tài khoản mong đợi, vùng và tiền tố. STS và SSM nhận cùng thông tin đăng nhập do SDK xử lý ở mỗi thao tác. Các quyền IAM là rào chắn thực sự. Xem [AWS và IAM](aws.md).
- Việc liệt kê dùng siêu dữ liệu. Việc đọc giá trị diễn ra ở những thao tác cần đến chúng, gồm so sánh, chạy, xuất, khôi phục, kiểm tra việc ghi và kiểm tra xung đột khi nhập. Các giá trị đi qua bộ nhớ của các thành phần liên quan. Không có đảm bảo xóa sạch các bản sao do thư viện, hệ điều hành hay WebView tạo ra.
- Hiện và sao chép đòi hỏi nhập lại mật khẩu của cửa sổ. Việc hiện kéo dài tối đa 15 giây và bị ẩn khi mất tiêu điểm. Ứng dụng cố gắng xóa bản sao sau 30 giây hoặc khi khóa và thoát, nếu nội dung vẫn không đổi. Các trình quản lý khác có thể lưu lịch sử.
- Việc xuất tạo một tập tin văn bản thuần mới trong thư mục dự án, với quyền `0600` trên Unix. Hãy giữ nó ngoài Git và các công cụ đồng bộ. Việc nhập không xóa tập tin gốc. Hãy kiểm tra định dạng dấu ngoặc kép và ký tự thoát của bộ đọc ở đích. Đừng bao giờ chạy một tập tin biến như một script.
- Việc nhập cục bộ ghi cả lô giá trị trong một giao dịch. Việc đăng ký các liên kết là một bước riêng. Nếu bước đó thất bại, hãy kiểm tra các khóa đã ghi và làm lại bản xem trước.
- Trong SSM, việc tạo dùng `Overwrite=false`. Để đổi một khóa, ứng dụng tra cứu phiên bản trước khi ghi, giữ nguyên định danh KMS và xác minh phiên bản đã ghi bằng cách đọc lại. SSM không cung cấp thao tác so sánh và hoán đổi nguyên tử. Hãy tránh chỉnh sửa đồng thời. Sau khi lỗi, hãy xem lịch sử trước khi thử lại. Việc nhập nhiều khóa có thể hoàn tất một phần.
- Khôi phục tạo ra một phiên bản khác của tham số. Thời hạn hiệu lực của thông tin đăng nhập phụ thuộc vào bên đã cấp nó. Nếu nghi ngờ bị lộ, hãy thu hồi nó ở nguồn, cấp một cái thay thế và khởi động lại các bên sử dụng. Cảnh báo 90 ngày chỉ là lời nhắc.
- Hoạt động lưu 200 sự kiện gần nhất cho mỗi kho khóa và người dùng hệ thống có thể sửa. Hãy dùng các kiểm soát kiểm toán của tài khoản AWS để điều tra độc lập.

## Phân phối {#distribuicao}

Trong lần kiểm tra cục bộ phiên bản 0.7.0 ngày 15/12/2026, `cargo audit` ghi nhận ba cảnh báo bảo trì trong `Cargo.lock` cho `zbus_names`, `zvariant` và `zvariant_derive`. Cây phụ thuộc của bản dựng Linux x86-64 dùng `dbus-secret-service` và loại trừ ba thư viện này. Hãy kiểm tra lại khi đổi nền tảng hoặc bật backend vòng chìa khóa bất đồng bộ.

Các gói chính thức được biên dịch và kiểm thử cục bộ. Việc đăng một tag hay một pull request không kích hoạt bản dựng nào. Tập tin `SHA256SUMS` đi kèm bản phân phối cho Linux. Hãy tải nó cùng với các gói và chạy `sha256sum --check --ignore-missing SHA256SUMS` trong thư mục tải về. So sánh tên và kết quả của từng tập tin đã tải.

Với ai duy trì một fork có GitHub Actions, quy trình tùy chọn `checks.yml` chỉ chấp nhận kích hoạt thủ công. Nó ghim các action theo commit, tra cứu npm và RustSec và kiểm thử một vòng chìa khóa dùng một lần. Một lần chạy thủ công trên tag của phiên bản cũng có thể tạo ra một chứng thực. Bản phát hành cục bộ không có chứng thực này. Hãy kiểm tra nguồn gốc được mô tả trong ghi chú phiên bản.

Với một gói được phân phối kèm chứng thực, hãy kiểm tra tập tin và tag mong đợi bằng GitHub CLI. Thay các trường bằng thông tin của phiên bản bạn đã tải.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Hãy so sánh commit được chứng thực với bản điều chỉnh bạn định cài. Một checksum riêng lẻ xác nhận tính toàn vẹn của bản sao, không cho biết ai đã tạo ra nó.

## Báo cáo sự cố {#comunicar-problemas}

Hãy dùng [kênh bảo mật riêng tư của GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) để mô tả phiên bản, tác động và cách tái hiện với dữ liệu giả. Đừng đăng khóa, định danh tài khoản thật, tập tin cấu hình, cơ sở dữ liệu cục bộ, nhật ký đầy đủ hay ảnh chụp màn hình các hồ sơ cá nhân trong các issue.
