# ADR-0004: Backend render Mermaid — mermaid-cli (mmdc)

Trạng thái: Đã chấp nhận
Ngày: 2026-12-01

## Bối cảnh

GUIDE.md §4.8/§11.3 yêu cầu một backend render Mermaid an toàn, có thể phát hiện
được, và có thể thay thế được, đồng thời cấm rõ ràng việc tự viết parser/renderer
Mermaid từ đầu bằng Rust, và cấm tự động tải ngầm Node.js/Chromium/các gói Mermaid.
Nghiên cứu đầy đủ ở `docs/research/phase-0-dependency-research.md` §4.

## Quyết định

Dùng `@mermaid-js/mermaid-cli` (`mmdc`) làm backend `DiagramRenderer` duy nhất ban
đầu, gọi như một subprocess với mảng argv tường minh (không bao giờ qua shell), đứng
sau trait `DiagramRenderer` theo đúng GUIDE §11.2.

## Lý do

- `mmdc` là CLI chính thức của dự án Mermaid và là đường render duy nhất có độ trưởng
  thành thực sự được kiểm chứng; nó bọc Puppeteer + Chromium headless.
- Có một số renderer Mermaid thuần Rust/WASM còn non (`mermaid-render`,
  `rusty-mermaid`, `fermaid`, `meraid`, `mmdr`), nhưng các tuyên bố về hiệu
  năng/độ chính xác chỉ là claim từ README của chính dự án, chưa có tín hiệu được
  dùng rộng rãi một cách độc lập — không đủ tin cậy để làm backend ban đầu cho một
  công cụ cần render diagram đúng theo mặc định.
- Dependency Node + Chromium là có thật và nặng; GUIDE yêu cầu phải phát hiện và báo
  cáo rõ ràng, không được giấu đi hay tự động cài đặt. Điều này hoàn toàn khả thi:
  gọi `mmdc --version` dưới dạng subprocess thuần với timeout cho phép vừa phát hiện
  sự tồn tại vừa lấy được phiên bản, mà không cần đến shell.

## Hệ quả

- Module `mermaid::backend` của `mdcv-diagram` gọi ra một executable `mmdc` có thể
  cấu hình đường dẫn, dựng argv tường minh (`-i`, `-o`, `-t`, `-w`/`-H`, `-b`, `-s`,
  `-c`, `-C`, `-p` khi cần — không bao giờ nội suy chuỗi), áp dụng timeout thực thi,
  và bắt lại stdout/stderr để chẩn đoán.
- CLI phải báo lỗi cụ thể, có thể hành động được (không phải lỗi chung chung) khi
  `mmdc` bị thiếu hoặc thấp hơn phiên bản yêu cầu, theo đúng GUIDE §14 ("chẩn đoán rõ
  ràng cho các dependency Mermaid bị thiếu").
- `DiagramRenderer` cố tình được giữ ở dạng trait để sau này có thể thay thế bằng một
  backend khác (ví dụ một renderer thuần Rust, một khi nó được kiểm chứng độc lập) mà
  không cần đụng vào các nơi gọi — đây là một trừu tượng hóa có chủ đích mà GUIDE yêu
  cầu (§11.2), không phải trừu tượng hóa non.
- Tài liệu (`docs/mermaid.md`) phải nêu rõ yêu cầu Node.js + Chromium và các bước cài
  đặt (GUIDE §11.3/§18).
