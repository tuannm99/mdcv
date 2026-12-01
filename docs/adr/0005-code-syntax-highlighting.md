# ADR-0005: Syntax highlighting mã nguồn trong HTML — syntect

Trạng thái: Đã chấp nhận
Ngày: 2026-12-01

## Bối cảnh

GUIDE.md §12 yêu cầu HTML renderer hỗ trợ "code syntax highlighting". Phase 0 không
nghiên cứu trước lựa chọn này (phạm vi Phase 0 chỉ gồm Markdown parser, YAML, PPTX,
Mermaid, ảnh/SVG), nên quyết định được chốt ngay tại Phase 4 khi nhu cầu thực sự phát
sinh, theo đúng nguyên tắc tránh trừu tượng hóa non của GUIDE.

Hai hướng khả thi:
1. Highlight phía server lúc build (Rust), sinh HTML tĩnh có class/màu sẵn.
2. Highlight phía client bằng JavaScript (vd `highlight.js`, `Prism`).

GUIDE §11.7 đã thể hiện rõ thiên hướng chung của toàn bộ output HTML: ưu tiên output
tĩnh, xác định (deterministic), không bắt buộc JavaScript lúc runtime khi có thể làm
được lúc build. Áp dụng cùng tinh thần đó cho code highlighting.

## Quyết định

Dùng crate **syntect** (`v5`, `default-features = false, features =
["default-fancy"]`) để highlight code block lúc build, sinh ra `<span class="...">`
theo scope token (`ClassedHTMLGenerator` + `ClassStyle::Spaced`), kèm file CSS sinh từ
một theme syntect đi kèm (bundled theme, không tự vẽ bộ màu token riêng).

## Lý do

- `default-fancy` dùng backend regex thuần Rust (`fancy-regex`), không cần Oniguruma
  (thư viện C) như `default-onig` — giữ build chain thuần Rust, không thêm yêu cầu
  toolchain C mới (khác với rủi ro Node/Chromium của Mermaid, vốn đã được chấp nhận và
  tài liệu hóa riêng ở ADR-0004; không có lý do chấp nhận thêm một yêu cầu hệ thống
  tương tự cho một tính năng nhỏ hơn nhiều).
- `syntect` là crate Rust trưởng thành nhất cho syntax highlighting (port của
  TextMate/Sublime Text grammar), bundled sẵn syntax và theme phổ biến
  (`default-syntaxes`/`default-themes`, qua `dump-load`), không cần tự tải thêm
  resource nào lúc chạy.
- Dùng `ClassedHTMLGenerator` (class-based) thay vì các hàm `highlighted_html_for_*`
  (inline-style) để giữ đúng yêu cầu "Semantic HTML" và "CSS variables nên được sinh từ
  theme token, tránh giá trị cứng" của GUIDE §12 — màu token nằm trong file CSS sinh
  một lần từ theme syntect, không lặp lại thành inline style ở từng span.
- Bảng màu token cú pháp (keyword, string, comment, ...) nằm ngoài phạm vi 9 màu theme
  schema đã chốt ở ADR Phase 2 (`colors.*` chỉ có vai trò chung: primary, text,
  background, ...); vì vậy bảng màu token dùng theme syntect bundled sẵn, không mở
  rộng schema `mdcv-theme` thêm field mới chỉ để phục vụ Phase 4 — việc này có thể
  xem xét lại sau khi có nhu cầu thực tế (vd người dùng muốn theme syntax riêng theo
  theme mdcv).

## Hệ quả

- `code_background`/font code của theme mdcv vẫn điều khiển khung bao ngoài
  (`<pre>`/`<code class="code">`), còn màu từng token cú pháp do CSS sinh từ theme
  syntect bundled (mặc định: `InspiredGitHub`, một theme nền sáng, hợp với palette
  trung tính mặc định của `themes/default`).
- Không cần JavaScript lúc runtime cho syntax highlighting trong chế độ tĩnh — khớp
  với yêu cầu "không bắt buộc JavaScript lúc runtime cho pre-rendered static mode"
  (GUIDE §11.7, áp dụng tương tự ở đây).
- Ngôn ngữ không nhận diện được (không khớp token nào trong syntax set bundled, hoặc
  không có `lang` trong fence) rơi về plain text đã escape, không lỗi, không bịa ra
  highlighting giả.
