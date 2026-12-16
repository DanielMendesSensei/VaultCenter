# Cài đặt

VaultCenter được phát hành cho Linux x86-64. Các gói nằm ở [trang phiên bản trên GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), luôn kèm tập tin `SHA256SUMS` để kiểm tra các bản tải về.

!!! tip "Muốn AI cài đặt giúp?"
    Nếu bạn dùng một tác nhân có thể chạy lệnh, chẳng hạn Claude Code hoặc Codex, hãy sao chép [yêu cầu cài đặt](ai-setup.md) và dán vào cuộc trò chuyện. Tác nhân sẽ thực hiện các bước trong trang này và dừng lại ở những chỗ chỉ bạn mới làm được.

## Yêu cầu {#requisitos}

| Mục | Dùng để làm gì |
| --- | --- |
| Linux x86-64 với glibc 2.39 trở lên | Các bản dựng đã phát hành yêu cầu phiên bản này. Fedora 40+, Ubuntu 24.04+ và Debian 13+ đều đáp ứng. |
| Phiên đồ họa có Secret Service đã mở khóa, chẳng hạn GNOME Keyring | Lưu khóa mã hóa của kho khóa cục bộ. Không có vòng chìa khóa, ứng dụng từ chối lưu giá trị. |
| Zenity | Các cửa sổ xác nhận của hệ thống và bộ chọn dự án của MCP. Các gói RPM và DEB đã cài nó như một phần phụ thuộc. |
| AWS CLI v2 (tùy chọn) | Chỉ để kết nối tài khoản AWS, liệt kê hồ sơ và mở phần đăng nhập. |
| Python 3 và systemd của người dùng (tùy chọn) | Chỉ cho [sao lưu tự động lên S3](s3-backup.md) và [trình khởi chạy chương trình cục bộ](local-apps.md). |

## Chọn gói {#escolher-o-pacote}

| Tập tin | Nội dung |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Ứng dụng máy tính cho Fedora và các bản phái sinh. Kèm cả CLI và các chương trình tùy chọn trong `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Cùng nội dung cho Debian và Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Gói đầy đủ không có trình cài đặt: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, các script S3 và các unit của systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App dưới dạng plugin cục bộ cho Codex và ChatGPT Desktop. Với Claude, cùng tấm thẻ này đến từ máy chủ `vaultcenter mcp`, không cần gói bổ sung. Xem [Tác nhân và MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Tổng kiểm tra của tất cả các tập tin trên. |

## Kiểm tra các bản tải về {#conferir-os-downloads}

Tải `SHA256SUMS` về cùng thư mục với các gói và chạy:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Mỗi tập tin đã tải phải hiện `OK`. Tổng kiểm tra xác nhận bản sao còn nguyên vẹn, nhưng không cho biết ai đã tạo ra nó. Các gói được tác giả biên dịch cục bộ và không có chữ ký số. Mục [Phân phối](security.md#distribuicao) giải thích cách kiểm tra một chứng thực khi đã có.

## Cài đặt {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian và Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "Gói đầy đủ (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Hãy kiểm tra `~/.local/bin` đã nằm trong `PATH`. Ứng dụng máy tính mở bằng `vaultcenter-desktop`.

Thay `0.7.1` bằng phiên bản bạn đã tải. Sau khi cài, mở VaultCenter từ menu ứng dụng và làm theo [phần bắt đầu](quickstart.md).

!!! note "CLI trong các gói RPM và DEB"
    Các gói của hệ thống đặt CLI ở `/usr/lib/vaultcenter/bin`, nằm ngoài `PATH`. Để dùng `vaultcenter` trong terminal, hãy tạo một liên kết trong thư mục cá nhân của bạn:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Cập nhật {#atualizar}

Cài gói mới đè lên gói cũ. Danh mục, mật khẩu, dự án và liên kết vẫn ở nguyên chỗ. Trước một lần cập nhật lớn, hãy tạo một [bản sao lưu được mã hóa](local-vault.md#criar-uma-copia). Ghi chú của từng phiên bản nằm ở [Phiên bản](releases.md).

## Các tập tin nằm ở đâu {#onde-ficam-os-arquivos}

Trên Linux, danh mục nằm ở `~/.local/share/vaultcenter`, hoặc ở `$XDG_DATA_HOME/vaultcenter` khi biến đó được đặt. Để giữ hai bản cài đặt tách biệt, hãy đặt `VAULTCENTER_HOME` thành một đường dẫn tuyệt đối trước khi mở ứng dụng hoặc CLI. [Hướng dẫn về kho khóa cục bộ](local-vault.md#recuperar-em-outro-computador) có một ví dụ.

## Biên dịch từ mã nguồn {#compilar}

Cài Rust bản ổn định, Node.js 22.12 trở lên thuộc dòng 22 và [các điều kiện tiên quyết của Tauri 2](https://v2.tauri.app/start/prerequisites/). Trên Linux, cũng cần cài các tập tin phát triển của D-Bus, WebKitGTK 4.1 và GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Để tạo các gói Linux x86-64, hãy chạy ở thư mục gốc của dự án. Các biến ánh xạ ngăn đường dẫn thư mục cá nhân của bạn bị ghi vào các tệp nhị phân.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Các tệp thực thi nằm ở `target/release`. Thư mục `$out` nhận bốn gói và `SHA256SUMS`. Nếu chỉ cần CLI, không cần ứng dụng máy tính:

```sh
cargo install --locked --path cli
```

## Gỡ cài đặt {#desinstalar}

Tên gói trong hệ thống là `vault-center`. Gỡ bằng `sudo dnf remove vault-center` hoặc `sudo apt remove vault-center`. Danh mục ở `~/.local/share/vaultcenter` và mục trong vòng chìa khóa vẫn còn trên máy. Trước khi xóa thư mục đó, hãy kiểm tra bạn có một bản sao lưu khôi phục được: nếu không có, các giá trị sẽ không quay lại.
