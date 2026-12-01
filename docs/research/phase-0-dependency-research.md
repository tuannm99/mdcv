# Phase 0 — Báo cáo nghiên cứu dependency

Trạng thái: hoàn thành. Báo cáo này là cơ sở cho các quyết định ghi trong `docs/adr/`.
Ngày nghiên cứu: 2026-12-01. Các phiên bản crate là ảnh chụp tại thời điểm đó và sẽ
thay đổi theo thời gian.

## 1. Markdown parser — pulldown-cmark vs comrak

| | pulldown-cmark | comrak |
|---|---|---|
| Phiên bản mới nhất | 0.13.4 (tháng 5/2025) | 0.59.0 (tháng 10/2025) |
| Lượt tải | ~44M | thấp hơn, nhưng nhịp độ release rất tích cực |
| License | MIT | MIT / BSD-2 |
| Tuân thủ CommonMark | Đầy đủ | Đầy đủ, cộng thêm bộ test GFM 670/670, có ghi rõ phiên bản spec đã audit |
| AST | Không có — chỉ là một luồng `Event` dạng pull/iterator, xử lý ngay khi đọc | AST dạng arena có thể mutate thật sự (`typed_arena` + `RefCell`, có con trỏ parent/sibling/child) |
| Extension | Cờ bitflag trong `Options`: tables, footnotes, strikethrough, tasklists, `ENABLE_YAML_STYLE_METADATA_BLOCKS` (frontmatter) | Hơn 25 cờ trong `ExtensionOptions`, kể cả field `front_matter_delimiter` riêng; phạm vi rộng hơn |
| Khả năng làm custom directive | Đây là pattern đã được dùng phổ biến trong hệ sinh thái Rust: các preprocessor của mdBook (`mdbook-admonish`, "classy") duyệt luồng event và chèn marker mở/đóng quanh block; `pulldown-cmark-to-cmark` cho phép round-trip event ngược lại thành source cho các bộ lọc kiểu này | Cần một bước tiền xử lý văn bản trước khi parse vào arena, hoặc rewrite AST sau khi parse — nhiều cấu trúc hơn nhưng ít tiền lệ hơn cho cú pháp container *không chuẩn* |
| Tiền lệ trực tiếp cho pipeline IR đa output | **md2star-rs**: pipeline Markdown→DOCX/PPTX thuần Rust, dùng pulldown-cmark làm front-end, đưa vào một IR kiểu Pandoc, rồi tỏa ra thành PPTX writer, HTML, và backend Typst — kiến trúc giống hệt mục tiêu của mdcv. `pullup` (trên lib.rs) cũng xây một IR event đa định dạng dùng chung trên nền pulldown-cmark | Không tìm thấy tiền lệ tương tự |

Nguồn: [pulldown-cmark crates.io](https://crates.io/crates/pulldown-cmark), [pulldown-cmark releases](https://github.com/pulldown-cmark/pulldown-cmark/releases), [comrak crates.io](https://crates.io/crates/comrak), [comrak GitHub](https://github.com/kivikakk/comrak), [comrak docs.rs](https://docs.rs/comrak/latest/comrak/), [pullup trên lib.rs](https://lib.rs/crates/pullup).

Quyết định: xem [ADR-0001](../adr/0001-markdown-parser.md).

## 2. Sinh file PPTX / OOXML

Các crate pptx hiện có trong Rust (`ppt-rs`, `rpptx`, `deckmint`, `pptx`, `pptxcraft`,
`pptx-rs2`) đều còn rất non (chưa đến 1 năm lịch sử thật sự), một vài crate có sự
lệch phiên bản giữa crates.io và GitHub, có nhiều fork cạnh tranh trùng lặp, và lời
quảng cáo kiểu "thực sự chạy được, không như các đối thủ hỏng" — đây là dấu hiệu của
một mảng hệ sinh thái còn hỗn loạn, chưa hội tụ, chứ không phải một crate có tín hiệu
được dùng ổn định nhiều năm.

`docx-rs` (bokuweb, v0.4.19, 494 sao, nhiều năm lịch sử commit, CI vẫn chạy) là một
crate thực sự trưởng thành, nhưng chỉ dành cho WordprocessingML (.docx), không phải
PresentationML (.pptx). Giá trị của nó chỉ là tiền lệ kiến trúc: xác nhận cách tiếp
cận đóng gói OPC (container ZIP + quan hệ `_rels` + tuần tự hóa XML từng phần) là khả
thi để một kỹ sư/nhóm nhỏ tự xây dựng và duy trì.

Các crate nền tảng cho phương án tự xây OOXML:
- `zip` (fork zip2 đang được duy trì, v9.9.0, MSRV 1.89) — hỗ trợ ghi dạng streaming
  (`ZipWriter::new_stream()`) với backpressure qua bounded channel, phù hợp với tiêu
  chuẩn kỹ thuật về tiêu thụ tài nguyên có giới hạn.
- `quick-xml` — nhanh hơn `xml-rs` khoảng 50–70 lần theo benchmark đã công bố, hỗ trợ
  đọc gần như zero-copy, hỗ trợ serde, API streaming kiểu StAX phù hợp để sinh XML
  slide theo chương trình.

Cấu trúc tối thiểu của một file `.pptx` hợp lệ đã được tài liệu hóa rõ ràng và có
phạm vi giới hạn (không phải bài toán nghiên cứu mở): `[Content_Types].xml`, `_rels/.rels`
ở gốc, `ppt/presentation.xml` cùng `_rels` của nó, ít nhất một `slideMaster`/
`slideLayout`/`theme`, và `ppt/slides/slideN.xml` mỗi file kèm `_rels` riêng.

Nguồn: [ppt-rs crates.io](https://crates.io/crates/ppt-rs), [ppt-rs GitHub](https://github.com/yingkitw/ppt-rs), [rpptx trên crates.io](https://crates.io/crates/rpptx/0.5.0/code), [deckmint docs.rs](https://docs.rs/deckmint/latest/deckmint/), [docx-rs crates.io](https://crates.io/crates/docx-rs/0.2.2), [docx-rs GitHub](https://github.com/bokuweb/docx-rs), [zip2 GitHub](https://github.com/zip-rs/zip2), [Cấu trúc OOXML PresentationML — tài liệu OfficeDev](https://github.com/OfficeDev/open-xml-docs/blob/main/docs/presentation/structure-of-a-presentationml-document.md).

Quyết định: xem [ADR-0003](../adr/0003-pptx-generation-approach.md).

## 3. Serialization, xử lý lỗi, logging, CLI

- **serde_yaml** đã bị chính tác giả deprecate và archive từ **tháng 3/2024** (bản
  release cuối cùng `0.9.34+deprecated`); dependency `unsafe-libyaml` của nó bị RustSec
  gắn cờ là không còn bảo trì (RUSTSEC-2024-0320 / -0449). Fork được RustSec khuyến
  nghị rõ ràng là **serde_norway**. `serde_yaml_ng` là fork đổi tên được dùng rộng rãi
  nhất nhưng không được RustSec khuyến nghị chính thức. `serde_yml` có advisory lỗ
  hổng riêng (RUSTSEC-2025-0068) và bản thân nó cũng đã bị archive — không nên dùng.
  `serde-saphyr` (parser thuần Rust, không phụ thuộc libyaml) là một lựa chọn đang
  hoạt động tích cực nhưng có API khác (không có `Value`/`Mapping`), cần viết lại thật
  sự chứ không chỉ thay thế đơn giản.
- **serde / serde_json** vẫn là lựa chọn tiêu chuẩn không có gì tranh cãi, không phát
  hiện vấn đề gì.
- **thiserror** (2.x) + **anyhow** (1.x) vẫn là cặp đôi được đồng thuận trong giai
  đoạn 2025–2026: thiserror cho lỗi kiểu dữ liệu, có thể match ở các crate thư viện;
  anyhow cho báo cáo lỗi giàu ngữ cảnh ở ranh giới ứng dụng. Cần tránh anti-pattern:
  trả về `anyhow::Error` từ public API của crate thư viện.
- **tracing** + **tracing-subscriber** (0.3.23) vẫn đang được bảo trì tích cực;
  `EnvFilter` được thêm `Clone` từ bản 0.3.20. `tracing-appender` có thể dùng nếu sau
  này cần log ra file.
- **clap** vẫn ở major version 4.x (nhánh 4.5.x/4.6.x) tính đến cuối 2025; bản 5.0.0
  mới chỉ tồn tại dưới cờ tính năng `unstable-v5`, chưa phát hành chính thức. API
  derive được xác nhận là cách tiếp cận hiện đại.

Nguồn: [espanso#1937](https://github.com/espanso/espanso/issues/1937), [Figment PR#154](https://github.com/SergioBenitez/Figment/pull/154), [balzac PR#62](https://github.com/getbalzac/balzac/pull/62), [thiserror vs anyhow](https://reintech.io/blog/thiserror-vs-anyhow-rust-error-handling), [tracing-subscriber CHANGELOG](https://docs.rs/crate/tracing-subscriber/latest/source/CHANGELOG.md), [clap CHANGELOG](https://github.com/clap-rs/clap/blob/main/CHANGELOG.md).

Quyết định: xem [ADR-0002](../adr/0002-yaml-serialization.md) (riêng cho YAML; các mục
còn lại không cần ADR vì không có lựa chọn thay thế thực sự cần cân nhắc).

## 4. Backend render Mermaid

- `@mermaid-js/mermaid-cli` (mmdc) bản mới nhất trên npm là **12.2.0**. Nó bọc
  **Puppeteer + Chromium headless** — được xác nhận ngay trong tài liệu của chính CLI
  này ("render diagram ... bằng trình duyệt Chromium headless thông qua Puppeteer").
  Đây là một dependency runtime nặng và bắt buộc, mdcv phải phát hiện và báo lỗi rõ
  ràng, không được tự động cài ngầm (GUIDE §4.8/§11.3).
- Các flag liên quan: `-i/--input`, `-o/--output` (đuôi file quyết định svg/png/pdf),
  `-t/--theme` (đã xác nhận `default`/`forest`/`dark`/`neutral`; riêng `base` cần kiểm
  tra lại với đúng phiên bản cài đặt lúc triển khai), `-w/--width` (mặc định 800),
  `-H/--height` (mặc định 600), `-b/--backgroundColor` (`transparent`, tên màu, hoặc
  hex), `-s/--scale` (chỉ áp dụng cho PNG), `-c/--configFile`, `-C/--cssFile`,
  `-p/--puppeteerConfigFile`.
- Phát hiện sự tồn tại/phiên bản: chạy `mmdc --version` dưới dạng gọi argv thuần (không
  qua shell) kèm timeout — khớp đúng yêu cầu "không shell interpolation".
- Có một số renderer Mermaid thuần Rust (`mermaid-rs-renderer`/`mmdr`,
  `mermaid-render`, `rusty-mermaid`, `fermaid`, `meraid`) nhưng các tuyên bố về hiệu
  năng/độ bao phủ chỉ là claim từ README của chính dự án, chưa có tín hiệu được dùng
  rộng rãi độc lập. Chưa đủ tin cậy để làm backend ban đầu; nên theo dõi như một
  backend plug-in tương lai.

Nguồn: [mermaid-cli npm](https://www.npmjs.com/package/@mermaid-js/mermaid-cli), [mmdc man page](https://linuxcommandlibrary.com/man/mmdc), [mermaid.cli README](https://github.com/mermaidjs/mermaid.cli/blob/master/README.md), [tài liệu flag CLI của mmdc](https://tessl.io/registry/tessl/npm-mermaid-js--mermaid-cli/11.6.0/files/docs/cli.md).

Quyết định: xem [ADR-0004](../adr/0004-mermaid-rendering-backend.md).

## 5. Xử lý ảnh và SVG

- Crate `image` (v0.25.10) decode được PNG/JPEG/GIF/WebP/BMP/TIFF/ICO/AVIF, v.v.,
  nhưng chỉ xử lý ảnh raster — **không hỗ trợ SVG**.
- Chuẩn SVG trong hệ sinh thái Rust: **usvg** (parse) / **resvg** (rasterize), hiện do
  tổ chức **Linebender** quản lý (chuyển từ RazrFalcon, đổi license kép
  Apache-2.0/MIT từ bản resvg 0.45.0, tháng 2/2025). Bản mới nhất resvg 0.48.1, usvg
  0.49.0, vẫn release tích cực đến 2026.
- `imagesize` (v0.15.0) chỉ đọc đủ số byte cần thiết để lấy width/height của ảnh
  raster mà không cần decode toàn bộ — rất phù hợp để lấy metadata cho asset registry
  với chi phí thấp.

Nguồn: [image crate docs.rs](https://docs.rs/crate/image/latest), [usvg crates.io](https://crates.io/crates/usvg), [Blog Linebender — đổi license resvg](https://linebender.org/blog/tmil-14/), [imagesize crates.io](https://crates.io/crates/imagesize).

Không có ADR riêng — vì không có lựa chọn cạnh tranh đáng tin cậy nào khác cho cả
đường raster lẫn SVG, nên quyết định này được ghi thẳng dưới dạng một mục quyết định
thường trong `ARCHITECTURE.md` §Asset Pipeline.
