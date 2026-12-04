# PPTX renderer (`mdcv-render-pptx`) — ghi chú triển khai Phase 7

Nền tảng: [ADR-0003](adr/0003-pptx-generation-approach.md) (tự sinh OOXML bằng `zip` +
`quick-xml`), `GUIDE.md` §13.

## Tiến độ

| Bước | Nội dung | Trạng thái |
|---|---|---|
| 7.1 | Khung package | Code + test xong; người dùng xác nhận file hiển thị đủ 3 slide trống |
| 7.2 | Text: heading, paragraph, list, inline style, link, blockquote, code block | Xong; người dùng đã kiểm tra bằng PowerPoint |
| 7.3 | Layout: region, layout dự phòng, cảnh báo tràn | Xong; người dùng đã kiểm tra bằng PowerPoint |
| 7.4 | Ảnh | Code + test xong, chưa mở thử bằng PowerPoint |
| 7.5 | Table (`a:tbl`) | Code + test xong, chưa mở thử bằng PowerPoint |
| 7.6 | Mermaid | Code + test xong, đã chạy với `mmdc` thật; chưa mở thử bằng PowerPoint |

Bước 7.1–7.3 được review riêng. Theo yêu cầu của người dùng, 7.4–7.6 làm liền một lượt.

## Bước 7.1 — khung package

### Đã làm

Mỗi slide trong `Document` thành một slide **trống** trong file `.pptx`. Kích thước,
màu, font và nền lấy từ theme.

API: `mdcv_render_pptx::render(&Document, &Theme) -> PptxResult<RenderedPptx>`, trả về
`bytes` (file `.pptx` hoàn chỉnh) và `diagnostics`.

### Cấu trúc code (`crates/mdcv-render-pptx/src/`)

| File | Trách nhiệm |
|---|---|
| `ooxml/package.rs` | Part, relationship, content types, ghi ZIP |
| `ooxml/units.rs` | Nơi duy nhất đổi sang EMU (1 in = 914400 EMU) |
| `ooxml/xml.rs` | Cây element nhỏ, serialize qua `quick-xml` |
| `parts/` | Nội dung từng part: presentation, master/layout/slide, theme, docProps |
| `renderer.rs` | Ghép các part và quan hệ giữa chúng |
| `diagnostics.rs` | Cảnh báo cho nội dung chưa được render |

`ooxml/` không biết gì về IR hay theme.

### Cấu trúc file sinh ra

```
[Content_Types].xml
_rels/.rels
ppt/presentation.xml                    → slideMaster, theme, slide1..N
ppt/slideMasters/slideMaster1.xml       → slideLayout, theme   (nền slide nằm ở đây)
ppt/slideLayouts/slideLayout1.xml       → slideMaster          (layout "Blank")
ppt/theme/theme1.xml
ppt/slides/slideN.xml                   → slideLayout
docProps/core.xml, docProps/app.xml
```

### Quyết định phát sinh (chưa có ADR)

1. **`[Content_Types].xml` và `.rels` được sinh tự động** từ danh sách part, để không
   lệch với nội dung thật.
2. **Output ổn định theo byte:** tắt feature `time` của `zip`, không ghi thời gian hay
   tên người dùng vào `docProps`.
3. **Nền đặt ở slide master**, các slide kế thừa. Người dùng đổi nền ở một chỗ.
4. **Ánh xạ màu theme:**

   | Slot PowerPoint | Màu mdcv |
   |---|---|
   | `dk1` / `lt1` | `text` / `background` |
   | `dk2` / `lt2` | `primary` / `surface` |
   | `accent1`..`accent6` | `primary`, `secondary`, `accent`, `muted`, `border`, `code_background` |
   | `hlink` / `folHlink` | `accent` / `secondary` |

   Theme tối (`text` sáng, `background` tối) sẽ làm `dk1` là màu sáng. Cần xem lại khi
   làm theme `dark` ở Phase 8.
5. **Font:** `heading` → major, `body` → minor, chỉ dùng `family`. Danh sách `fallback`
   bị bỏ qua vì DrawingML không có cơ chế tương đương. Font không được nhúng vào file.
   Font `code` sẽ dùng trực tiếp trên text run ở bước 7.2.
6. **Kích thước slide** ngoài khoảng 1–56 in (giới hạn của PresentationML) trả lỗi
   `PptxError::SlideSize`.
7. **Không bỏ nội dung âm thầm:** mỗi block cấp cao nhất chưa render sinh một
   `Diagnostic::UnsupportedBlock` (block lồng bên trong không báo riêng).

### Dependency thêm

`zip` 9 (chỉ bật feature `deflate`) và `quick-xml` 0.42, đúng theo ADR-0003.

## Kiểm tra

### Tự động

`cargo test -p mdcv-render-pptx` mở lại file sinh ra và kiểm tra: XML well-formed, mọi
relationship trỏ tới part có thật, content types khớp danh sách part, số và id slide,
kích thước EMU, màu/font/nền, escape ký tự đặc biệt, diagnostics, output ổn định.

Ngày 2026-12-01: toàn workspace 94 test pass, 1 test `ignored` (cần `mmdc` thật),
`cargo clippy --workspace --all-targets -- -D warnings` và `cargo fmt --check` sạch.

### Kiểm tra độc lập (chạy tay, không nằm trong test suite)

Ngày 2026-12-01, `python-pptx` mở được file của theme `default` và `corporate` (3
slide), đọc đúng kích thước, layout, title; thêm một slide rồi lưu lại không lỗi.

### Mở thử thủ công (PowerPoint)

Người dùng đã mở thử file mẫu và xác nhận hiển thị đủ 3 slide trống. Các mục chưa được
xác nhận để trống trong checklist bên dưới. File cũng chưa được validate theo XSD của
OOXML.

Tạo file mẫu (chạy ở thư mục gốc repo):

```sh
mdcv build <input.md> --to pptx -o target/skeleton.pptx [--theme <theme>]
```

Checklist khi mở trên Windows:

- [ ] Mở được, không có hộp thoại "PowerPoint found a problem / repair".
- [x] Hiển thị đủ 3 slide trống.
- [ ] Tỉ lệ 16:9.
- [ ] Design → Variants hiển thị đúng màu và font của theme.
- [ ] Thêm được slide mới, lưu lại được.

## Bước 7.2 — text

Mục "Cấu trúc file sinh ra" ở trên có thêm `slideLayout2.xml` ("Title Only"), và
slide có link thì có thêm relationship external.

### Luồng xử lý

```
IR ──content.rs──▶ model.rs ──placement.rs──▶ parts/shapes.rs ──▶ XML
     (+diagnostics)            (vị trí shape)
```

| File mới | Trách nhiệm |
|---|---|
| `content.rs` | IR → model; nơi sinh diagnostics, kể cả cho phần tử lồng bên trong |
| `model.rs` | Paragraph/run/segment, độc lập với IR và XML |
| `placement.rs` | Đặt shape từ trên xuống (**tạm**, bước 7.3 thay bằng region) |
| `parts/shapes.rs` | Model → DrawingML |
| `ooxml/uri.rs` | Lọc và percent-encode link |

### Quyết định phát sinh (chưa có ADR)

1. **Title:** heading mở đầu slide (mọi level) vào title placeholder, slide dùng
   layout "Title Only"; slide còn lại dùng "Blank". Cỡ chữ theo level của heading.
   Vị trí title kế thừa từ master, chỉ ghi đè khi title được ước lượng dài hơn 1 dòng.
   Master có thêm `p:txStyles`.
2. **Gộp text liên tiếp vào một text box** để PowerPoint tự dàn dòng. Code block cấp
   cao nhất là shape riêng có nền `code_background`.
3. **Code trong list hoặc blockquote** nằm chung text box: dùng font code, không có
   nền, dùng màu chữ thường.
4. **Màu chữ code** chọn `text` hoặc `background`, cái nào tương phản hơn với
   `code_background`. Cần vậy vì theme `default` có `code_background` trùng `text`.
5. **Giãn dòng** là số point cố định `size × line_height` (giống CSS). Không dùng phần
   trăm, vì phần trăm của PowerPoint tính trên dòng đơn chứ không trên cỡ chữ.
6. **List:** bullet và đánh số native. Mỗi mục có số đều ghi `startAt`, vì đoạn chen
   giữa làm PowerPoint đánh số lại. Lồng sâu quá level 8 bị giữ ở level 8 (thụt lề
   vẫn tăng). Số bắt đầu ngoài 1–32767 bị kẹp vào khoảng này.
7. **Link:** chỉ `http`, `https`, `mailto` bấm được. Link tương đối, anchor và scheme
   khác (`file:`, `javascript:`) giữ dạng chữ và sinh `Diagnostic::LinkNotExported`.
8. **Blockquote:** thụt lề, chữ nghiêng, đoạn văn dùng màu `muted`. Không có vạch trái.
9. Màu và font tham chiếu theme (`schemeClr`, `+mj-lt`, `+mn-lt`) nên đổi theme trong
   PowerPoint có tác dụng. Riêng font code ghi trực tiếp tên font.

Không thêm dependency.

### Kiểm tra (2026-12-02)

- Workspace: 104 test pass, 1 `ignored`; `clippy -D warnings` và `fmt --check` sạch.
- `python-pptx` (chạy tay) đọc được deck mẫu của `default` và `corporate`: đúng title,
  layout, link; với deck mẫu, đáy ước lượng của mọi shape nằm trong slide.
- Người dùng đã mở thử `target/text-default.pptx` bằng PowerPoint, cả 5 mục đều đạt:

  - [x] Không có hộp thoại repair.
  - [x] Tiêu đề hiện trong Outline view.
  - [x] Bullet, đánh số, thụt lề đúng; sửa được text.
  - [x] Slide 3: khối code đọc được, không đè lên đoạn trên và dưới.
  - [x] Link bấm được khi trình chiếu.

  Tạo lại deck từ `target/sample-7.2.md` bằng lệnh ở mục "Mở thử thủ công".

## Bước 7.3 — layout và cảnh báo tràn

> **Cập nhật (ADR-0007):** giới hạn "tối đa một region nội dung" mô tả bên dưới không
> còn nữa. Cách chọn layout và gán nội dung vào vùng hiện tại: [regions.md](regions.md).

Thay thế phần đặt shape tạm của 7.2. Các mô tả về layout "Blank"/"Title Only" và
title được kéo cao khi dài ở các mục trên **không còn đúng**.

### API

```rust
render(&Document, &Theme, &LayoutSet, &RenderOptions) -> PptxResult<RenderedPptx>
```

`RenderOptions { layout, slide_layouts }`: layout cho cả deck, và ghi đè theo số
slide (từ 1). Không chỉ định thì dùng `title-content` (`FALLBACK_LAYOUT`). Caller phải
load `LayoutSet` với đúng kích thước slide của theme.

`LayoutSet` bắt buộc có `title-content` gồm region `title` và đúng một region khác,
nếu không trả `PptxError::MissingFallbackLayout`.

### Quyết định phát sinh (chưa có ADR)

1. **Vai trò region:** region tên `title` nhận heading mở đầu slide; region còn lại
   nhận toàn bộ nội dung. Layout không có `title` thì heading nằm trong nội dung.
2. **Layout dùng được** khi có tối đa một region nội dung. Với `layouts.yaml` của
   `default`:

   | Dùng được | Chưa dùng được (từ 2 region nội dung) |
   |---|---|
   | `title`, `title-content`, `section-divider`, `image-focus`, `code-focus`, `architecture`, `closing` | `two-columns`, `three-columns`, `image-text`, `quote`, `comparison` |

   Lý do: chưa có cú pháp gán nội dung vào region, tự chia là đoán (GUIDE §8 hoãn chọn
   layout tự động). `section-divider` chỉ có `title`, nên chỉ dùng được cho slide
   chỉ có heading.
3. **Fallback:** layout không tồn tại, có nhiều region nội dung, hoặc không đủ chỗ thì
   dùng `title-content`, kèm `Diagnostic::LayoutFallback`. Không mất nội dung.
4. **Layout PowerPoint:** mỗi layout dùng được thành một slide layout cùng tên (kể cả
   khi deck không dùng tới). Title placeholder lấy vị trí và căn lề từ region
   `title`, slide kế thừa. Master lấy theo `title-content`. Vùng nội dung vẫn là text
   box, **chưa phải body placeholder**, nên slide mới tạo trong PowerPoint chỉ có sẵn
   ô title.
5. **Căn lề:** `align` của region áp cho đoạn văn (ngang) và text box (dọc). Chữ trong
   code block luôn căn trái. Region có nhiều shape được canh dọc theo chiều cao ước
   lượng.
6. **Vị trí** lấy theo `Region::content_area()` (đã trừ `padding`).
7. **Tràn:** `Diagnostic::Overflow { slide, region, percent }` khi chiều cao ước lượng
   vượt region (dung sai 0,5 pt), cho cả title. Nội dung giữ nguyên, không cắt, không
   thu nhỏ chữ.
8. **Theme không có `layouts.yaml`** (`corporate`): renderer không tự xử lý;
   `mdcv-cli` dùng layout của `default` (xem [cli.md](cli.md)).

Dependency: thêm `mdcv-layout` (nội bộ), `serde_norway` cho test.

### Kiểm tra (2026-12-02)

- Workspace: 114 test pass, 1 `ignored`; `clippy -D warnings` và `fmt --check` sạch.
- `python-pptx` (chạy tay) đọc được deck mẫu, vị trí shape khớp `layouts.yaml`.
- Người dùng đã mở thử deck mẫu bằng PowerPoint, cả 6 mục đều đạt. Lệnh tạo deck:

  ```sh
  mdcv build target/sample-7.3.md --to pptx -o target/layout-default.pptx \
    --slide-layout 1=section-divider --slide-layout 3=architecture \
    --slide-layout 4=closing --slide-layout 5=two-columns
  ```

  Kỳ vọng 2 cảnh báo: slide 5 fallback từ `two-columns`, slide 6 tràn region
  `content`.

  - [x] Mở không có hộp thoại repair.
  - [x] Slide 1: tiêu đề ở giữa slide.
  - [x] Slide 3: nội dung canh giữa cả ngang lẫn dọc.
  - [x] Slide 4: title và nội dung canh giữa theo chiều ngang.
  - [x] Slide 6: nội dung tràn xuống dưới (đúng kỳ vọng).
  - [x] Menu Layout hiện tên các layout của mdcv.

## Bước 7.4–7.6 — ảnh, table, Mermaid

### API

`RenderOptions<'a>` có thêm:

| Trường | Ý nghĩa |
|---|---|
| `markdown_dir` | Thư mục file Markdown, gốc để resolve ảnh. `None` thì ảnh bị thiếu, kèm cảnh báo |
| `asset_dirs` | Thư mục ảnh bổ sung |
| `mermaid` | `Mermaid { renderer, cache_dir, options }`. `None` thì sơ đồ bị thiếu, kèm cảnh báo |

Lỗi mới (đều ghi số slide): `PptxError::Asset` (ảnh thiếu, URL remote, path thoát
khỏi thư mục cho phép, sai định dạng), `PptxError::Diagram` (Mermaid lỗi),
`PptxError::ImageConversion`. Cách xử lý giống HTML renderer: không tạo file thiếu ảnh.

### Code mới

| File | Trách nhiệm |
|---|---|
| `media.rs` | Resolve qua `mdcv-assets`, đổi định dạng, render Mermaid, dedup |
| `parts/graphics.rs` | `p:pic` và `a:tbl` |
| `placement.rs` (mở rộng) | Chia chiều cao cho ảnh, độ rộng cột và chiều cao hàng |

### Quyết định phát sinh (chưa có ADR)

**Ảnh**

1. PNG, JPEG, GIF nhúng nguyên byte. WebP đổi sang PNG.
2. SVG nhúng bản gốc (`asvg:svgBlip`) kèm PNG dự phòng, cạnh dài tối đa 2400 px,
   phóng tối đa 4×.
3. **Bảo mật:** mặc định `usvg` đọc mọi file cục bộ mà `<image href>` trỏ tới. Khi
   rasterize, resolver này bị tắt, chỉ vẽ ảnh `data:`. Có test, và đã kiểm tra là
   test fail khi bỏ dòng chặn. SVG gốc được nhúng không chỉnh sửa, nên tham chiếu
   ngoài bên trong nó (nếu có) vẫn còn.
4. Ảnh giữ tỉ lệ (contain). Ảnh raster không bị phóng to quá kích thước tự nhiên
   (96 px = 1 in), SVG được phóng tự do. Nhiều ảnh chia nhau chiều cao còn lại, không
   thu dưới 72 pt (khi đó báo tràn).
5. Title của ảnh (`![alt](a.png "title")`) thành caption bên dưới. `alt` thành mô tả
   của shape. Không ghi đường dẫn nguồn vào file.
6. Ảnh nằm trong câu, list item hoặc ô table được chuyển thành shape riêng ngay sau
   khối đó, kèm `Diagnostic::InlineImageMoved`. Ảnh trong tiêu đề slide không được
   xuất (`UnsupportedBlock`).
7. Dedup theo `AssetRegistry`; mỗi slide chỉ một relationship cho một media.

**Table**

8. Bảng native, style ghi trực tiếp theo theme (hàng header nền `surface`, chữ đậm;
   viền `border`), không dùng table style có sẵn của PowerPoint.
9. Cỡ chữ bằng 0,8 × body. Độ rộng cột tỉ lệ với ô dài nhất (kẹp trong 6–40 ký tự).
   Hàng thiếu ô được bù ô trống.

**Mermaid**

10. **Nhúng PNG, không nhúng SVG.** SVG của Mermaid thường đặt nhãn trong
    `<foreignObject>`, PowerPoint không đảm bảo vẽ được (đây là hiểu biết về định
    dạng, chưa thử trong PowerPoint). GUIDE §11.8 cho phép dùng PNG.
11. Scale mặc định 3, nền trong suốt; ghi đè qua `DiagramOptions` (`format` luôn là
    PNG). Sơ đồ được phóng tối đa 1,5× kích thước tự nhiên.
12. Cache qua `DiagramCache`; sơ đồ giống nhau chỉ lưu một media.
13. Mermaid theme **chưa** tự suy ra từ theme mdcv; nền trong suốt nên theme tối cần
    đặt `DiagramOptions.theme`.

### Dependency thêm

| Crate | Lý do |
|---|---|
| `resvg` 0.49 | Rasterize PNG dự phòng cho SVG; cùng phiên bản `usvg` đang dùng |
| `image` (`png`, `webp`) | Đổi WebP sang PNG |
| `imagesize` | Đọc kích thước PNG của sơ đồ |

### Kiểm tra (2026-12-02)

- Workspace: 130 test pass, 1 `ignored` (cần `mmdc`); `clippy -D warnings` và
  `fmt --check` sạch.
- Test của crate (46): mở lại package, kiểm tra media, relationship, content type,
  tính portable, tỉ lệ ảnh, dedup, bảng, cache và lỗi Mermaid (dùng renderer giả).
- Chạy tay với `mmdc` thật (cài tạm ngoài repo): test
  `real_mmdc_renders_a_flowchart_to_svg` pass; deck mẫu có flowchart và sequence
  diagram. Đã xem trực tiếp PNG nhúng trong file: đủ nhãn, đúng dấu tiếng Việt.
- `python-pptx` mở và lưu lại được deck mẫu, đọc đúng bảng và ảnh.
- **Chưa mở deck 7.4–7.6 bằng PowerPoint.** Tạo lại:

  ```sh
  mdcv build target/sample-7.x.md --to pptx -o target/media-default.pptx \
    --mmdc /duong/dan/mmdc --slide-layout 4=architecture --slide-layout 5=architecture
  ```

  - [ ] Mở không có hộp thoại repair.
  - [ ] Slide 1: ảnh PNG và caption.
  - [ ] Slide 2: ảnh SVG hiển thị đúng (kể cả chữ).
  - [ ] Slide 3: bảng chỉnh sửa được, căn lề cột đúng, link bấm được.
  - [ ] Slide 4–5: sơ đồ rõ nét, đủ chữ.

### Cài `mmdc`

mdcv không tự tải runtime (ADR-0004). Cần Node.js và
`npm install -g @mermaid-js/mermaid-cli` (kèm Chromium của Puppeteer).

## Tách nội dung tràn

`mdcv build ... --to pptx --split-overflow` viết tiếp nội dung không vừa sang các slide
sau, lặp lại tiêu đề. Text ngắt giữa các đoạn (hoặc mục list), code giữa các dòng,
bảng giữa các hàng (lặp hàng tiêu đề); ảnh chuyển sang slide sau thay vì thu quá nhỏ.
Ghi chú ở phần đầu, footnote ở phần cuối, số slide đếm theo file kết quả.

Chỉ áp dụng cho layout có **một** vùng nội dung; layout nhiều vùng vẫn chỉ cảnh báo.
Quyết định dựa trên chiều cao **ước lượng**, nên có thể tách sớm hoặc vẫn tràn nhẹ. Một
đoạn văn dài hơn cả slide không bị cắt. Không tự chạy khi không có cờ.

## Giới hạn hiện tại

- Table: chỉ tách bảng dài khi có `--split-overflow`; chưa có gộp ô. PowerPoint có thể làm
  hàng cao hơn ước lượng.
- Ảnh, bảng nằm trong list hoặc quote không giữ mức thụt lề.
- Vùng nội dung là text box, không phải placeholder của PowerPoint.
- Chiều cao chỉ **ước lượng** theo số ký tự (không có font metrics; ký tự rộng như CJK
  bị ước lượng thiếu). Cảnh báo tràn có thể báo thiếu hoặc báo thừa; region có nhiều
  shape vẫn có thể chồng nhau.
- Không kiểm tra tràn theo chiều ngang (dòng được giả định tự xuống hàng).
- Code được tô màu theo ngôn ngữ của khối (`syntect`), màu được chỉnh để đủ tương phản
  với nền code. Code lồng trong list hay quote không có nền nên không tô.
- `elements.bullet.color` trong theme chưa được dùng.
- Ảnh: xem [asset-pipeline.md](asset-pipeline.md). Ảnh, ghi chú, số slide:
  [regions.md](regions.md).

## Ghi chú liên quan

`crates/mdcv-diagram/tests/fixtures/fake-mmdc.sh` từng được commit với mode `100644`,
làm 10 test của `mdcv-diagram` fail với `PermissionDenied` (và thêm 1 test fail ở crate
khác). Sau khi đổi thành `100755`, toàn bộ test pass.

## Footnote

Số tham chiếu viết nhỏ phía trên; nội dung nằm cuối vùng nội dung cuối cùng, cỡ chữ
bằng 70%, và được tính vào cảnh báo tràn. Đây là chữ thường, không phải footer cố định
ở đáy slide. Layout chỉ có tiêu đề không chứa được footnote nên được thay bằng layout
mặc định, kèm cảnh báo.
