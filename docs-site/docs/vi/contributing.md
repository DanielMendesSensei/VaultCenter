# Đóng góp

VaultCenter là mã nguồn mở theo [giấy phép MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Hãy dùng dữ liệu giả và một thư mục tạm để thử nghiệm. Đừng đính kèm tập tin `.env`, ảnh chụp màn hình của tài khoản thật hay danh mục SQLite. Với các lỗi bảo mật, hãy dùng [kênh riêng tư](security.md#comunicar-problemas).

## Cấu trúc mã nguồn {#estrutura-do-codigo}

| Thư mục | Nội dung |
| --- | --- |
| `core/` | Phần lõi bằng Rust: kho khóa cục bộ, mã hóa, AWS, ủy quyền, yêu cầu, luân chuyển và sao lưu. |
| `cli/` | CLI `vaultcenter`, máy chủ MCP và các tệp nhị phân `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` và `vaultcenter-session`. |
| `src-tauri/` | Ứng dụng máy tính bằng Tauri 2. |
| `src/` | Giao diện bằng React, các danh mục ngôn ngữ và kiểu dáng. |
| `scripts/` | Đóng gói Linux, dịch vụ S3, các unit của systemd và kiểm thử vòng chìa khóa. |
| `plugins/` | Plugin cục bộ có thẻ xem xét cho các máy khách MCP. |
| `tests/` | Kiểm thử giao diện bằng Playwright. |
| `docs-site/` | Tài liệu này, viết bằng MkDocs. |

## Kiểm tra cục bộ {#verificacao-local}

Sau khi cài [các điều kiện tiên quyết để biên dịch](install.md#compilar), chạy ở thư mục gốc:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Các bài kiểm thử vòng chìa khóa dùng một phiên dùng một lần. Đừng bao giờ chạy kiểm thử trên kho khóa thật của bạn.

## Tài liệu {#documentacao}

Tiếng Bồ Đào Nha của Brazil là ngôn ngữ gốc. Các trang nằm ở `docs-site/docs/pt-BR/` và mỗi bản dịch nằm trong một thư mục mang mã ngôn ngữ, với cùng tên tập tin. Nhãn điều hướng và văn bản giao diện của từng ngôn ngữ nằm ở `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` tạo `mkdocs.yml` và chỉ đưa vào các ngôn ngữ đã dịch đủ mọi trang. Khi sửa một trang tiếng Bồ Đào Nha, hãy cập nhật các bản dịch hoặc ghi rõ trong pull request những bản nào còn chậm. Giữ nguyên các mã định danh tiêu đề (`{#...}`), các khối mã và các đường dẫn, không dịch.

## Bản dịch của ứng dụng {#traducoes-do-app}

Quy trình sửa hoặc thêm một ngôn ngữ giao diện nằm ở [Ngôn ngữ](languages.md#como-contribuir).

## Thương hiệu {#marca}

Chữ V kết hợp hai dải gấp màu xanh lá và xanh bạc hà. Ở giữa, phần cắt hình lục giác gợi nhớ khớp cơ cấu của một chiếc két. Tập tin gốc là `public/vaultcenter.png`, một ảnh PNG 1024 × 1024 có nền trong suốt, và các biểu tượng phân phối được tạo bằng `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Thiết kế và mã nguồn dùng cùng giấy phép MIT.

Các biểu tượng trong tài liệu này đến từ [Lucide](https://lucide.dev/), cùng bộ biểu tượng dùng trong ứng dụng, theo giấy phép ISC.
