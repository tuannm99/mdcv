# ADR-0003: Sinh PPTX — tự xây OOXML bằng zip + quick-xml

Trạng thái: Đã chấp nhận
Ngày: 2026-12-01

## Bối cảnh

GUIDE.md §4.7/§13 yêu cầu output PowerPoint native, có thể chỉnh sửa được (text,
shape, table phải editable — không bao giờ được là screenshot nguyên slide), và yêu
cầu một lựa chọn đã được nghiên cứu, có lý do rõ ràng giữa: dùng một crate PPTX có
sẵn, xây dựng theo pattern của `docx-rs`, hoặc tự sinh OOXML bằng thư viện ZIP + XML.
Nghiên cứu đầy đủ ở `docs/research/phase-0-dependency-research.md` §2.

## Quyết định

Tự sinh package OOXML trực tiếp, dùng crate `zip` (fork zip2) cho phần container ZIP
và `quick-xml` để serialize XML. Không dùng bất kỳ crate PPTX có sẵn nào làm
dependency cốt lõi của mdcv.

## Lý do

- Mọi crate PPTX Rust hiện có (`ppt-rs`, `rpptx`, `deckmint`, `pptx`, `pptxcraft`,
  `pptx-rs2`) đều chưa đến 1 năm tuổi, một số có sự lệch phiên bản giữa crates.io và
  GitHub, có các fork cạnh tranh trùng lặp, và nội dung quảng cáo kiểu "chạy thật sự,
  không như đối thủ hỏng" — đây là dấu hiệu của một mảng hệ sinh thái chưa hội tụ,
  chưa được kiểm chứng, không phù hợp để làm nền tảng cho một tính năng cốt lõi của
  engine (nguyên tắc 13 của GUIDE: "lựa chọn dependency phải có lý do rõ ràng").
- `docx-rs` thực sự trưởng thành (494 sao, nhiều năm lịch sử, CI vẫn hoạt động) nhưng
  chỉ dành riêng cho WordprocessingML — không thể sinh PresentationML. Giá trị của nó
  chỉ là tiền lệ kiến trúc: xác nhận cách tiếp cận đóng gói OPC (container ZIP +
  `[Content_Types].xml` + `_rels` + XML từng phần) là khả thi để một đội nhỏ/một kỹ
  sư tự xây dựng và sở hữu.
- `zip` (v9.9.0, đang được bảo trì tích cực, MSRV 1.89) hỗ trợ ghi dạng streaming với
  backpressure có giới hạn, khớp với tiêu chuẩn kỹ thuật về tiêu thụ tài nguyên có
  giới hạn (GUIDE §17).
- `quick-xml` nhanh hơn `xml-rs` khoảng 50–70 lần theo benchmark đã công bố, hỗ trợ
  đọc gần như zero-copy và serde, API streaming kiểu StAX phù hợp để sinh XML slide
  theo chương trình.
- Cấu trúc tối thiểu của một file `.pptx` hợp lệ đã được tài liệu hóa đầy đủ và có
  phạm vi giới hạn (`[Content_Types].xml`, `_rels` gốc, `presentation.xml` cùng
  `_rels`, một `slideMaster`/`slideLayout`/`theme`, XML từng slide + `_rels`) — đây
  không phải một bài toán nghiên cứu mở, giúp giảm rủi ro khi tự làm.
- Tự xây dựng là phương án duy nhất cho toàn quyền kiểm soát việc sinh element
  `p:sp`/`p:txBody`/`a:tbl` — đây chính là điều mà yêu cầu bắt buộc của GUIDE về đối
  tượng native thực sự editable đòi hỏi; một crate wrapper còn non và chưa được audit
  không thể được tin tưởng để đảm bảo tính chất này.

## Hệ quả

- `mdcv-render-pptx/src/ooxml/` chịu trách nhiệm: registry content-types, quản lý
  relationship, chuyển đổi đơn vị/tọa độ (EMU) (GUIDE §13.2 — tập trung một nơi,
  không rải rác), serialize từng phần, và đóng gói ZIP.
- Đây là gánh nặng triển khai lớn hơn và kéo dài hơn so với việc dùng một crate có
  sẵn; cần dự trù ngân sách cho Phase 7 tương ứng, và chia nhỏ phạm vi theo từng bước
  (khung slide → text → ảnh → table → nhúng Mermaid), theo đúng nguyên tắc "làm theo
  từng bước" của GUIDE.
- Test tích hợp phải mở file PPTX sinh ra và kiểm tra trực tiếp cấu trúc
  ZIP/XML/relationship (GUIDE §13.3), vì không có bộ test sẵn của một crate upstream
  nào để dựa vào.
- Chỉ xem xét lại ADR này nếu một trong các crate PPTX còn non chứng minh được độ ổn
  định nhiều năm và có lịch sử audit thực sự trước khi Phase 7 bắt đầu.
