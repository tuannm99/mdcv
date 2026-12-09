# Kế hoạch triển khai theo phase của mdcv

Thứ tự phase bám theo `GUIDE.md` §19, không thay đổi — nghiên cứu Phase 0 không cho
thấy lý do để sắp xếp lại hay gộp phase. Mỗi phase dưới đây liệt kê deliverable cụ thể
đầu tiên theo các crate/quyết định đã chốt trong `ARCHITECTURE.md`, cùng checkpoint
phải báo cáo trước khi chuyển sang phase tiếp theo (theo quy tắc làm việc 2 của GUIDE:
giải thích ngắn gọn thiết kế trước khi triển khai; quy tắc 18: không tự ý chuyển phase
mà không review).

| Phase | Deliverable | Phụ thuộc ADR/quyết định |
|---|---|---|
| 0 | Báo cáo nghiên cứu, ADR, đề xuất kiến trúc này (hiện tại) | — |
| 1 | Khung Cargo workspace; parser của `mdcv-core` (pulldown-cmark) xây Document IR theo §2; frontmatter, ranh giới slide, node ảnh, node Mermaid; chẩn đoán parser + test | ADR-0001 |
| 2 | `mdcv-theme`: kiểu dữ liệu schema YAML, loader (serde_norway), validator, resolver inheritance, theme mặc định | ADR-0002 |
| 3 | `mdcv-assets`: resolve, load ảnh local, nhận diện định dạng (image/usvg/imagesize), registry, dedup, cache, test an toàn path | §5 quyết định ảnh/SVG |
| 4 | `mdcv-render-html`: output HTML, sinh CSS từ theme token, font, layout cơ bản, navigation, render ảnh, SVG Mermaid pre-render | phụ thuộc Phase 1–3 |
| 5 | `mdcv-layout`: registry, named region, validate, content fitting, overflow, fallback | §4 quyết định layout |
| 6 | `mdcv-diagram`: trait `DiagramRenderer`, backend mmdc, output SVG/PNG, cache, tích hợp HTML, test tích hợp (cần `mmdc` trong CI) | ADR-0004 |
| 7 | `mdcv-render-pptx`: bộ sinh package OOXML tự xây, module chuyển đổi đơn vị EMU, slide, text/shape/table editable, tích hợp theme+layout, nhúng Mermaid, relationship ảnh, chẩn đoán overflow | ADR-0003 (phase lớn nhất — chia nhỏ phạm vi theo rủi ro 1 ở ARCHITECTURE.md §8) |
| 8 | Các theme có sẵn (default, corporate, minimal, dark, editorial, startup), mỗi theme kèm `theme.yaml` + `layouts.yaml` + README + preview, không chứa branding bên thứ ba nào | §3/§4 quyết định |
| 9 | `mdcv-cli` (clap v4 derive), bộ tài liệu đầy đủ (§18), benchmark, pipeline visual regression (LibreOffice headless → PDF → ảnh), chuẩn bị release | tất cả phase trước |

### Điều chỉnh thứ tự (2026-12-02)

Làm `mdcv-cli` **bản cơ bản** (lệnh `build`) và cú pháp gán nội dung vào region
**trước Phase 8**. Lý do: 5 trong 12 layout chưa dùng được vì thiếu cú pháp này, nên
làm theme trước dễ phải sửa lại; và không có CLI thì khó xem trước theme. Phần còn lại
của Phase 9 giữ nguyên vị trí.

| Việc kéo lên | Trạng thái |
|---|---|
| CLI cơ bản ([docs/cli.md](docs/cli.md)) | Code + test xong |
| Cú pháp region/layout trong Markdown ([docs/regions.md](docs/regions.md)) | Code + test xong |

Sửa lỗi kèm theo (2026-12-04): HTML renderer làm inline code không đọc được với theme
`default` (chữ trùng màu nền), và nền trắng của bộ tô màu cú pháp đè lên nền code của
theme. Cách chọn màu chữ code giờ nằm ở `mdcv-theme` (`Colors::code_foreground`), dùng
chung cho HTML và PPTX; nền tối dùng bộ màu `base16-ocean.dark`.

Bổ sung (2026-12-04):

- CI trên GitHub Actions (`.github/workflows/ci.yml`): `fmt`, `clippy`, `test`, và một job
  chạy với `mmdc` thật (`scripts/smoke-mermaid.sh` chạy được cả ở máy local).
- Output DOCX (mở rộng ngoài `GUIDE.md`, [ADR-0006](docs/adr/0006-docx-output.md)):
  code + test xong, **chưa kiểm tra bằng Word**. Xem
  [docs/docx-renderer.md](docs/docx-renderer.md).

- Ví dụ end-to-end (`examples/technical/`, `GUIDE.md` §22) và `README.md`: xong.
  Phát hiện khi viết: footnote chưa bật nên `[^1]: từ` bị hiểu là link reference và
  nội dung không hiện ra. Đã sửa bằng cách hỗ trợ footnote.

- Phase 8: đủ 6 theme, mỗi theme có `theme.yaml`, `layouts.yaml`, `README.md`, ảnh
  xem trước HTML. Thêm `extends` cho `layouts.yaml`; theme tối đảo slot màu trong PPTX,
  DOCX và dùng Mermaid tối. **Chưa kiểm tra bằng PowerPoint/Word.**

- Directive ảnh, ghi chú thuyết trình, số slide, header, footer
  ([ADR-0008](docs/adr/0008-image-notes-footer.md), chờ duyệt): code + test xong, **chưa
  kiểm tra bằng PowerPoint/Word**.

- Phase 9, CLI: `validate`, `inspect`, `theme list|inspect|validate|create`, `version`,
  `--verbose`: code + test xong.

- Font đi kèm theme (`@font-face` cho HTML), logo theme, giới hạn kích thước đầu vào và
  độ sâu lồng nhau: code + test xong. Logo **chưa kiểm tra bằng PowerPoint/Word**.

- Kiểm tra hình ảnh bằng LibreOffice trong CI ([docs/visual-testing.md](docs/visual-testing.md)):
  PPTX và DOCX mở được; đã sửa các lỗi hiển thị phát hiện qua ảnh.

- Theme cấu hình được Mermaid (`elements.mermaid`), fixture flowchart/sequence/class/ER
  chạy với `mmdc` thật, benchmark ([docs/performance.md](docs/performance.md)).

- Tài liệu `GUIDE.md` §18, `CHANGELOG.md`, workflow phát hành (tạo bản nháp khi push
  tag; chạy lần đầu với `v0.1.0`), [checklist phát hành](docs/release-checklist.md): xong.
  Sửa thêm: GIF thành khung tĩnh trong PPTX/DOCX; HTML không xuất link chạy được script.
  **Còn lại:** kiểm tra thủ công bằng PowerPoint/Word, duyệt ADR-0008, phát hành.

- Đợt bổ sung (2026-12-05): tô màu code trong PPTX/DOCX, sơ đồ theo màu theme, màu nền
  slide và callout, viền/đổ bóng/ảnh nền, file cấu hình và ảnh `https`,
  `--split-overflow`, nhúng TTF vào DOCX. ADR-0009 đến ADR-0011 **chờ duyệt**.
  **Còn lại:** kiểm tra bằng Microsoft Office, duyệt ADR-0008–0011, phát hành.

## Kế hoạch tiếp theo: ghép nhiều file thành một tài liệu

Trạng thái (2026-12-09): **code + test xong**, [ADR-0012](docs/adr/0012-merge-directory.md)
**chờ duyệt**; xem [docs/cli.md](docs/cli.md#ghép-một-thư-mục). Chưa có: đổi link `.md`
giữa các file thành link nội bộ. Trước đây `mdcv build` chỉ nhận một file. Mục tiêu: `mdcv build docs/ --to docx -o book.docx`, dùng được với bộ tài liệu có
sẵn mà không phải đổi tên hay sửa file.

Thứ tự file, lấy theo nguồn đầu tiên có:

1. Danh sách khai báo trong file cấu hình (`--config`, mở rộng ADR-0010).
2. File mục lục của thư mục (`SUMMARY.md`, `README.md`, `index.md`): theo thứ tự link
   tới các file `.md` trong đó. File mục lục đứng đầu.
3. Sắp theo tên, so số theo giá trị (`2-` trước `10-`).

File không được mục lục nhắc tới thì xếp sau, theo tên, kèm cảnh báo; không tự bỏ file.
Danh sách khai báo ở (1) thì ngược lại: chỉ ghép những file được liệt kê. Có cách in ra
thứ tự sẽ ghép mà không build, để kiểm tra và chép vào file cấu hình.

Ghép ở mức Document IR (không nối chuỗi Markdown):

- Ảnh resolve theo thư mục của từng file; footnote không đụng nhau giữa các file.
- Title và theme lấy từ file cấu hình, nếu không có thì từ file đầu tiên.
- Mỗi file bắt đầu trang mới (DOCX) hoặc slide mới (PPTX).
- Link giữa các file `.md`: bản đầu chỉ cảnh báo (đã làm), bản sau đổi thành link nội bộ.

## Checkpoint báo cáo (mỗi phase, theo GUIDE §20)

- Đã triển khai gì, file nào bị đụng tới.
- Các quyết định thiết kế phát sinh trong lúc triển khai mà chưa có ADR nào chốt sẵn.
- Dependency nào được thêm và vì sao.
- Test đã chạy và kết quả (`cargo fmt`, `cargo clippy`, `cargo test`).
- Giới hạn/hạn chế đã biết.
- Xin xác nhận trước khi bắt đầu phase tiếp theo.

## Definition of Done

Theo dõi theo đúng `GUIDE.md` §21, không nhắc lại ở đây để tránh có hai nguồn sự thật
khác nhau. Một phase chưa được coi là "xong" cho đến khi các mục liên quan ở §21 có
thể thỏa mãn được, dù danh sách đầy đủ chỉ thực sự đóng lại ở Phase 9.
