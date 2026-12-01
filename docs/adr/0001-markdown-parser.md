# ADR-0001: Markdown parser — pulldown-cmark

Trạng thái: Đã chấp nhận
Ngày: 2026-12-01

## Bối cảnh

mdcv cần một front-end Markdown tương thích CommonMark, có thể mở rộng bằng các
directive tùy biến (`::: layout two-columns`, directive ảnh, metadata slide/speaker
notes), và phải nạp dữ liệu vào một Document IR độc lập với renderer (GUIDE.md §3,
§6, §9) — chứ không sinh HTML trực tiếp. Hai ứng viên thực tế: `pulldown-cmark` và
`comrak`. Nghiên cứu đầy đủ ở `docs/research/phase-0-dependency-research.md` §1.

## Quyết định

Dùng **pulldown-cmark** (0.13.x) làm Markdown parser.

## Lý do

- Đây là lựa chọn mặc định/de-facto trong hệ sinh thái Rust để xây dựng IR riêng; đã
  có tiền lệ trực tiếp (`md2star-rs`) thực hiện đúng pattern IR-dùng-chung/nhiều-
  renderer mà mdcv đang hướng tới, dựa trên pulldown-cmark.
- Mô hình luồng event của nó là cơ chế phổ biến, ít ma sát nhất để phát hiện cú pháp
  container/directive tùy biến (tiền lệ: các preprocessor của mdBook), mà không cần
  fork hay sửa đổi bản thân parser.
- Hỗ trợ frontmatter sẵn (`ENABLE_YAML_STYLE_METADATA_BLOCKS`) và các cờ extension
  (tables, footnotes, strikethrough, tasklists) đáp ứng đủ yêu cầu input ở GUIDE §2.1.
- AST dạng arena của comrak "đầy đủ sẵn" hơn, nhưng mdcv sẽ bỏ ngay bất kỳ AST gốc
  nào của parser để chuyển sang Document IR riêng — phần cấu trúc thêm đó không mang
  lại nhiều giá trị, trong khi câu chuyện về custom directive của comrak lại ít tiền
  lệ hơn.

## Hệ quả

- Module parser của mdcv-core chịu trách nhiệm xây Document IR trực tiếp từ luồng
  `pulldown_cmark::Event`; không có kiểu AST trung gian tổng quát nào khác.
- Cú pháp directive tùy biến (container dạng `:::`) được phát hiện và parse như một
  lớp tiền/song xử lý trên luồng event, theo đúng pattern preprocessor của mdBook,
  không phải bằng cách sửa đổi parser.
- Việc giữ nguyên source gốc của fence Mermaid (GUIDE §11.5) khá đơn giản vì luồng
  event trả về nguyên văn nội dung code block.
- Phương án dự phòng nếu việc phát hiện directive trở nên quá mong manh trong lúc
  prototype Phase 1: quay lại AST arena của comrak, đánh đổi lấy khả năng rewrite
  trước khi parse với cái giá là bỏ kiến trúc event-stream đã chọn. Chỉ xem xét lại
  khi thực sự gặp vấn đề này, và cần một ADR mới.
