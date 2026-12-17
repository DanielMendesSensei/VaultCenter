---
title: Ngôn ngữ
---

# Các ngôn ngữ của VaultCenter

Giao diện ứng dụng máy tính chọn ngôn ngữ theo tùy chọn của hệ thống. Để đổi, hãy dùng bộ chọn trước khi mở khóa hoặc trong **Cài đặt**. Tùy chọn **Ngôn ngữ hệ thống** khôi phục việc chọn tự động. Ứng dụng chỉ lưu mã của tùy chọn ngôn ngữ trong bộ nhớ cục bộ của giao diện.

Danh sách được chọn theo ấn bản 2025 của [Ethnologue 200](https://www.ethnologue.com/insights/ethnologue200/), xếp theo tổng số người nói tiếng mẹ đẻ và ngôn ngữ thứ hai, theo [danh sách công khai có thứ hạng](https://www.jetpunk.com/user-quizzes/1349201/200-most-spoken-languages-on-a-map?device=phone). Ấn bản được cố định để việc xếp hạng lại hằng năm không làm mất những ngôn ngữ đã có. Danh sách phân biệt các biến thể của tiếng Ả Rập và tiếng Trung. Tiếng Bồ Đào Nha dùng biến thể của Brazil. Khi không có ngôn ngữ phù hợp, giao diện dùng tiếng Anh.

## Phạm vi và việc rà soát {#cobertura-e-revisao}

Các danh mục nằm trong ứng dụng. Việc đổi ngôn ngữ hoạt động không cần mạng. Không có nội dung nào của kho khóa được gửi đi dịch. Tên biến, dữ liệu dự án, đường dẫn tập tin và tham chiếu được chèn vào sau khi dịch. Terminal, mô tả công cụ của MCP và bộ chọn bên ngoài của Zenity giữ nguyên ngôn ngữ gốc. Thẻ MCP App theo ngôn ngữ của máy khách AI, với cùng các ngôn ngữ như ứng dụng, và dùng tiếng Anh khi ngôn ngữ của máy khách không có trong danh sách. Tài liệu này được viết bằng tiếng Bồ Đào Nha của Brazil và được AI dịch sang các ngôn ngữ của giao diện. Mỗi trang đã dịch đều có thông báo rằng chưa được người bản ngữ rà soát.

Các bản dịch có AI hỗ trợ và vẫn cần người bản ngữ rà soát. Công việc chỉ dùng văn bản tĩnh và có sử dụng các mô hình [NLLB-200](https://huggingface.co/facebook/nllb-200-distilled-600M) và [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) trong môi trường cục bộ. Các mô hình này không được phân phối cùng VaultCenter. Chữ Shahmukhi của tiếng Punjab miền Tây được chuyển tự để thích nghi. Các lựa chọn tiếng Trung dùng vốn từ kỹ thuật viết chung, kèm điều chỉnh theo vùng. Ngô, Tấn và Tương xuất phát từ tiếng Trung giản thể. Mân Nam và Khách Gia xuất phát từ chữ phồn thể. Các danh mục tiếng Ả Rập Sudan và Algeria cũng dùng chung thuật ngữ với tiếng Ả Rập chuẩn.

Với các bản dịch được đánh dấu là tự động, nút **English** cho phép đối chiếu nội dung của một hộp thoại trước khi quyết định. Các hộp xác nhận gốc của hệ thống cũng hiển thị bản tham chiếu tiếng Anh. Hãy kiểm tra thư mục, môi trường, hành động và đích đến trước khi cho phép. Khi còn nghi ngờ, hãy hủy yêu cầu.

| Thứ hạng | Ngôn ngữ | Tên trong bộ chọn | Mã |
| ---: | --- | --- | --- |
| 1 | Tiếng Anh | English | `en` |
| 2 | Tiếng Quan Thoại | 简体中文 | `zh-Hans` |
| 3 | Tiếng Hindi | हिन्दी | `hi` |
| 4 | Tiếng Tây Ban Nha | Español | `es` |
| 5 | Tiếng Ả Rập chuẩn hiện đại | العربية | `ar` |
| 6 | Tiếng Pháp | Français | `fr` |
| 7 | Tiếng Bengal | বাংলা | `bn` |
| 8 | Tiếng Bồ Đào Nha của Brazil | Português (Brasil) | `pt-BR` |
| 9 | Tiếng Nga | Русский | `ru` |
| 10 | Tiếng Indonesia | Bahasa Indonesia | `id` |
| 11 | Tiếng Urdu | اردو | `ur` |
| 12 | Tiếng Đức | Deutsch | `de` |
| 13 | Tiếng Nhật | 日本語 | `ja` |
| 14 | Tiếng Pidgin Nigeria | Naijá | `pcm` |
| 15 | Tiếng Ả Rập Ai Cập | مصرى | `arz` |
| 16 | Tiếng Marathi | मराठी | `mr` |
| 17 | Tiếng Việt | Tiếng Việt | `vi` |
| 18 | Tiếng Telugu | తెలుగు | `te` |
| 19 | Tiếng Hausa | Hausa | `ha` |
| 20 | Tiếng Thổ Nhĩ Kỳ | Türkçe | `tr` |
| 21 | Tiếng Punjab miền Tây | پنجابی (شاہ مکھی) | `pnb` |
| 22 | Tiếng Swahili | Kiswahili | `sw` |
| 23 | Tiếng Tagalog | Tagalog | `tl` |
| 24 | Tiếng Tamil | தமிழ் | `ta` |
| 25 | Tiếng Quảng Đông | 粵語 | `yue` |
| 26 | Tiếng Ngô | 吴语 | `wuu` |
| 27 | Tiếng Ba Tư | فارسی | `fa` |
| 28 | Tiếng Hàn | 한국어 | `ko` |
| 29 | Tiếng Thái | ไทย | `th` |
| 30 | Tiếng Java | Basa Jawa | `jv` |
| 31 | Tiếng Ý | Italiano | `it` |
| 32 | Tiếng Gujarat | ગુજરાતી | `gu` |
| 33 | Tiếng Ả Rập Levant | العربية الشامية | `apc` |
| 34 | Tiếng Amhara | አማርኛ | `am` |
| 35 | Tiếng Kannada | ಕನ್ನಡ | `kn` |
| 36 | Tiếng Bhojpuri | भोजपुरी | `bho` |
| 37 | Tiếng Ả Rập Sudan | العربية السودانية | `apd` |
| 38 | Tiếng Yoruba | Yorùbá | `yo` |
| 39 | Tiếng Tấn | 晋语 | `cjy` |
| 40 | Tiếng Mân Nam | 閩南語 | `nan` |
| 41 | Tiếng Ba Lan | Polski | `pl` |
| 42 | Tiếng Myanmar | မြန်မာဘာသာ | `my` |
| 43 | Tiếng Ả Rập Algeria | الدارجة الجزائرية | `arq` |
| 44 | Tiếng Khách Gia | 客家話 | `hak` |
| 45 | Tiếng Lingala | Lingála | `ln` |
| 46 | Tiếng Ả Rập Maroc | الدارجة المغربية | `ary` |
| 47 | Tiếng Odia | ଓଡ଼ିଆ | `or` |
| 48 | Tiếng Ukraina | Українська | `uk` |
| 49 | Tiếng Tương | 湘语 | `hsn` |
| 50 | Tiếng Malayalam | മലയാളം | `ml` |

## Cách đóng góp {#como-contribuir}

1. Các văn bản gốc của giao diện là chuỗi nguyên văn bằng tiếng Bồ Đào Nha của Brazil được truyền cho `t()`. Dùng `node scripts/collect-i18n.mjs` để liệt kê các khóa được trích từ cây cú pháp.
2. Giữ một bản dịch cho mỗi văn bản trong `src/locales/<código>.json` và `src/native-locales/<código>.json`. Đừng bao giờ dịch nội dung của một trường như `{project}`. Đừng thêm các ký tự điều khiển hướng viết thủ công. Giao diện áp dụng việc cách ly hai chiều vào lúc hiển thị.
3. Chạy `npm run check:i18n`, `npm run build`, `npm run test:ui` và `cargo test --workspace --locked`. Kiểm tra các nút xác nhận và từ chối trong ngôn ngữ bạn sửa. Dùng dữ liệu tự nghĩ ra để kiểm tra các quy trình.
4. Khi mở một pull request bản dịch, hãy nêu ngôn ngữ và màn hình. Dùng các ví dụ giả và đừng đưa vào bí mật, tập tin cá nhân hay ảnh chụp màn hình có giá trị thật.
