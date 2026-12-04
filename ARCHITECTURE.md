# Đề xuất kiến trúc mdcv

## Trạng thái hiện tại (2026-12-04)

Phần từ mục 1 trở đi là **đề xuất ban đầu** của Phase 0, giữ lại làm lịch sử. Hiện
trạng:

| Crate | Trách nhiệm | Phụ thuộc nội bộ |
|---|---|---|
| `mdcv-core` | Document IR, parser | |
| `mdcv-assets` | tìm, kiểm tra, khử trùng ảnh | |
| `mdcv-theme` | schema, kế thừa, validate theme | |
| `mdcv-layout` | layout, gán nội dung vào vùng | core |
| `mdcv-diagram` | chạy `mmdc`, cache | |
| `mdcv-highlight` | tô màu cú pháp, dùng chung cho mọi renderer | theme |
| `mdcv-ooxml` | package, XML, media, theme DrawingML dùng chung cho Office | assets, diagram, theme |
| `mdcv-render-html` | HTML | core, theme, layout, assets, diagram |
| `mdcv-render-pptx` | PPTX | core, theme, layout, ooxml |
| `mdcv-render-docx` | DOCX | core, theme, ooxml |
| `mdcv-cli` | lệnh `mdcv` | tất cả |

Khác đề xuất: thêm `mdcv-ooxml` và `mdcv-render-docx`
([ADR-0006](docs/adr/0006-docx-output.md)); `mdcv-layout` phụ thuộc `mdcv-core` để HTML
và PPTX gán vùng giống nhau ([ADR-0007](docs/adr/0007-region-syntax.md)); IR không có
`sections` ([docs/document-ir.md](docs/document-ir.md)).


Đây là đề xuất kiến trúc cho Phase 0, theo yêu cầu ở `GUIDE.md` §19/§23. Đây là một đề
xuất để review, chưa được triển khai. Các quyết định về dependency được ghi lại dưới
dạng ADR trong `docs/adr/`; nghiên cứu làm căn cứ nằm ở `docs/research/`.

## 1. Workspace và ranh giới các crate

Áp dụng cấu trúc được đề xuất ở GUIDE §5, có một điều chỉnh về hướng phụ thuộc: asset
pipeline là nền tảng (parser, theme, và diagram đều cần tham chiếu `AssetId`), nên nó
nằm ngay trên `mdcv-core` thay vì nằm ngang hàng.

```
mdcv-core       — Document IR, parser (front-end pulldown-cmark), mô hình semantic, kiểu lỗi
mdcv-assets      — resolve asset, load/đọc metadata ảnh, registry/cache asset
mdcv-theme       — schema theme YAML, loader, validator, resolver inheritance
mdcv-layout      — registry layout, named region, constraint, fitting/overflow
mdcv-diagram     — trait DiagramRenderer, backend mermaid, pipeline asset diagram
mdcv-render-html — renderer HTML
mdcv-render-pptx — bộ sinh package OOXML + renderer PPTX
mdcv-cli         — CLI dựa trên clap, điều phối các crate trên
```

Hướng phụ thuộc (không có vòng lặp):

```
mdcv-core
   ├─> mdcv-assets  (tham chiếu asset được dùng bởi các node IR)
   ├─> mdcv-theme   (schema độc lập, không phụ thuộc IR)
   └─> mdcv-layout  (schema độc lập, không phụ thuộc IR)

mdcv-diagram  phụ thuộc mdcv-assets (đăng ký diagram đã render thành asset)

mdcv-render-html, mdcv-render-pptx
   phụ thuộc: mdcv-core, mdcv-theme, mdcv-layout, mdcv-assets, mdcv-diagram

mdcv-cli
   phụ thuộc tất cả các crate trên; bản thân không chứa logic nghiệp vụ nào
```

`mdcv-theme` và `mdcv-layout` cố tình **không** phụ thuộc vào `mdcv-core` —
chúng là các schema khai báo độc lập (nguyên tắc 3/4 của GUIDE: định nghĩa theme và
layout độc lập với renderer và tách biệt với nhau). Renderer là nơi duy nhất kết hợp
theme + layout + IR + asset + diagram lại với nhau.

## 2. Document IR (GUIDE §6)

Các kiểu cốt lõi (mang tính minh họa, sẽ được tinh chỉnh ở Phase 1):

```rust
pub struct Document {
    pub metadata: DocumentMetadata,
    pub sections: Vec<Section>,   // nhóm theo hướng HTML
    pub slides: Vec<Slide>,       // nhóm theo hướng presentation
}

pub struct Slide {
    pub id: NodeId,
    pub metadata: SlideMetadata,   // tên layout, background, override riêng theo slide
    pub regions: Vec<(RegionName, Vec<Block>)>, // nội dung gán vào các region đặt tên theo layout
    pub speaker_notes: Option<Vec<Block>>,
}

pub enum Block {
    Heading { level: u8, inline: Vec<Inline> },
    Paragraph(Vec<Inline>),
    List { ordered: bool, items: Vec<Vec<Block>> },
    Table(TableBlock),
    CodeBlock { lang: Option<String>, source: String },
    Blockquote(Vec<Block>),
    Image(ImageRef),       // tham chiếu mdcv-assets::AssetId, không chứa byte thô
    MermaidDiagram(MermaidDiagram),
    ThematicBreak,
    Directive(DirectiveBlock), // directive không nhận diện được/tùy biến, giữ lại để chẩn đoán
}

pub enum Inline {
    Text(String),
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Code(String),
    Link { target: String, title: Option<String>, inline: Vec<Inline> },
    Image(ImageRef),
}
```

Các bất biến quan trọng (nguyên tắc 10/11/14 của GUIDE):
- Mọi node đều mang một `NodeId` ổn định, và khi khả thi, một source span để chẩn
  đoán.
- Dữ liệu nhị phân của asset không bao giờ nằm trong IR — `ImageRef`/`MermaidDiagram`
  chỉ giữ `AssetId`, được resolve thông qua asset registry.
- `MermaidDiagram` giữ nguyên source fence gốc, độc lập với bất kỳ artifact đã render
  nào, để có thể regenerate diagram với theme/kích thước khác mà không cần parse lại.
- Một horizontal rule `---` ở top-level là ranh giới slide trong chế độ presentation;
  cần có một cách "thoát" rõ ràng (ví dụ một directive, hoặc quy định HR thường chỉ
  được coi là ranh giới khi ở top-level) để horizontal rule Markdown thông thường vẫn
  biểu diễn được — cú pháp chính xác sẽ chốt ở Phase 1 cùng với việc triển khai
  parser, vì đây là quyết định về quy tắc parse, không phải quyết định về hình dạng
  IR.
- Directive không nhận diện được/chưa hỗ trợ sẽ trở thành `Block::Directive` mang
  theo source thô, không bao giờ bị âm thầm bỏ qua (nguyên tắc 11 của GUIDE) — các
  renderer HTML/PPTX tự quyết định render một marker cảnh báo hay fail, tùy theo cấu
  hình mức độ nghiêm ngặt.

## 3. Theme Engine (GUIDE §7)

Schema ví dụ ở GUIDE §7.1 được áp dụng gần như nguyên vẹn cho v1, với các quyết định
cụ thể sau:
- `version: 1` là field số nguyên bắt buộc để đánh version schema; loader từ chối
  version chưa biết thay vì đoán mò khả năng tương thích.
- Đơn vị: màu là chuỗi hex (`#RRGGBB`/`#RRGGBBAA`), `size` trong typography tính theo
  point, `spacing` tính theo point, `slide.width`/`height`/`padding` tính theo inch
  (khớp với đơn vị gốc có thể chuyển đổi sang EMU của PPTX và lớp chuyển đổi EMU ở
  GUIDE §13.2) — renderer HTML tự chuyển point/inch sang px/rem CSS lúc render, không
  phải theme loader.
- Inheritance (`default -> corporate -> corporate-custom`) được resolve bằng cách
  merge ở cấp field: theme con chỉ cần chứa các key bị override; resolver duyệt qua
  chuỗi một lần, áp dụng các entry sau đè lên entry trước, phát hiện vòng lặp bằng
  cách theo dõi các tên theme đã đi qua trong quá trình resolve chuỗi.
- `mdcv-theme` không có kiểu dữ liệu đặc thù riêng cho renderer nào;
  `elements`/`assets` là các map key-string mở để renderer HTML/PPTX có thể đọc style
  component riêng của mình mà crate theme không cần biết đến từng renderer (giữ
  theme độc lập với renderer, theo nguyên tắc 3).

## 4. Layout Engine (GUIDE §8)

- Định nghĩa layout là YAML, có cấu trúc tương tự theme nhưng nằm ở crate riêng và
  file riêng (`layouts.yaml` theo từng thư mục theme, theo đúng yêu cầu ở GUIDE §8
  Phase 8 là mỗi theme có sẵn phải kèm layout riêng).
- Region dùng chung hệ tọa độ tính theo inch với `theme.slide`, được chuẩn hóa nội bộ
  sang EMU một lần duy nhất lúc resolve (một điểm chuyển đổi duy nhất, theo GUIDE
  §13.2).
- Validate lúc load: tên region phải duy nhất trong một layout, region không được đặt
  ngoài biên slide, và (ban đầu, chỉ là cảnh báo chứ chưa là lỗi) region chồng lấn sẽ
  bị gắn cờ — việc từ chối cứng khi chồng lấn có thể siết chặt lại sau khi có dữ liệu
  sử dụng thực tế.
- Việc fit nội dung / phát hiện overflow là trách nhiệm của layout engine, được cả hai
  renderer dùng chung giống hệt nhau — đây chính là cơ chế giúp nguyên tắc "nội dung
  không bao giờ bị cắt ngầm" không bị triển khai lặp lại hai lần.

## 5. Asset pipeline (GUIDE §10) và lựa chọn crate ảnh/SVG

Theo `docs/research/phase-0-dependency-research.md` §5: định dạng raster dùng crate
`image` (0.25.x), parse/rasterize SVG dùng `usvg`/`resvg` của Linebender (0.48–0.49.x,
đang được bảo trì tích cực, đổi license năm 2025), và probe kích thước nhanh dùng
`imagesize` (0.15.x) trước khi cần decode đầy đủ — giúp việc populate asset registry
rẻ hơn với các document có nhiều ảnh.

Thứ tự resolve bám theo GUIDE §10.2: resolve tương đối theo file Markdown gốc trước,
sau đó mới đến các thư mục asset đã cấu hình; từ chối bất kỳ path đã resolve nào nằm
ngoài các thư mục đó (ngăn path traversal) trước khi chạm vào filesystem.

## 6. Hệ thống con Mermaid (GUIDE §11)

Cấu trúc bám sát GUIDE §11.2. Trait `DiagramRenderer` được triển khai trước, và ban
đầu chỉ có một implementation dựa trên `mmdc` (ADR-0004); việc tích hợp vào asset
pipeline (GUIDE §11.6 diagram: source → IR → renderer → SVG/PNG → asset registry →
cả hai renderer) được làm một lần duy nhất, dùng chung cho HTML và PPTX, không lặp
lại riêng cho từng renderer.

Cache key = hash của (source Mermaid, phiên bản mmdc, tùy chọn render, theme, định
dạng output) — bất kỳ thay đổi nào cũng chỉ làm invalid artifact bị ảnh hưởng, theo
GUIDE §11.6.

## 7. Renderer (GUIDE §12, §13)

Renderer HTML và PPTX là các crate độc lập, không chia sẻ trait nền nào ngoài việc
cùng tiêu thụ chung một bộ input đã resolve (`Document`, `Theme` đã resolve, `Layout`
đã resolve, `AssetRegistry`, asset diagram đã render) — theo nguyên tắc 5 và quy tắc
làm việc 15 ("giữ việc render HTML và PPTX độc lập với nhau"). Logic dùng chung (ví
dụ chuyển đổi EMU) nằm ở crate sở hữu nó (`mdcv-render-pptx::ooxml::units`) thay vì
được kéo lên `mdcv-core` một cách chủ quan; nếu sau này HTML cũng cần cùng phép
chuyển đổi đó thì mới chuyển lên `mdcv-core` tại thời điểm đó, không làm trước
(nguyên tắc 12: tránh trừu tượng hóa non).

## 8. Các rủi ro chính đã xác định ở Phase 0

1. **PPTX là rủi ro triển khai lớn nhất.** Không có crate có sẵn nào đủ tin cậy để
   dựa vào (ADR-0003); mdcv tự sở hữu toàn bộ việc sinh package OOXML, bao gồm cả
   một rủi ro mà GUIDE nêu rõ: đảm bảo output thực sự mở được đúng trong Microsoft
   PowerPoint, chứ không chỉ là ZIP/XML hợp lệ về mặt cấu trúc. Giảm thiểu: chia nhỏ
   phạm vi theo từng bước (khung slide → text → ảnh → table → Mermaid) kèm test tích
   hợp kiểm tra file thật sinh ra từ Phase 7 trở đi, cộng với pipeline visual
   regression (GUIDE §16) cho phần mà việc validate cấu trúc không bắt được.
2. **Dependency Node/Chromium của Mermaid** nặng và nằm ngoài tầm kiểm soát của Rust.
   Giảm thiểu: phát hiện rõ ràng, báo lỗi có thể hành động được, và tài liệu hóa
   (ADR-0004); CI phải chuẩn bị sẵn môi trường `mmdc` hoạt động được để có test tích
   hợp đầy đủ (GUIDE §15.6).
3. **Cú pháp directive tùy biến** (container dạng `:::`) không được pulldown-cmark hỗ
   trợ ở cấp parser, phải được đặt thêm vào bằng tiền/hậu xử lý trên luồng event
   (ADR-0001). Rủi ro: việc phát hiện có thể mong manh với các trường hợp lồng nhau
   hoặc directive sai cú pháp. Giảm thiểu: định nghĩa và tài liệu hóa chính xác ngữ
   pháp directive ngay ở Phase 1 trước khi xây thêm lên trên, kèm chẩn đoán rõ ràng
   cho input sai (GUIDE §9).
4. **Sự biến động của crate YAML**: bản kế thừa của hệ sinh thái không do dtolnay bảo
   trì (`serde_norway`) còn mới hơn cả `serde_yaml` trước đây; độ bền bảo trì dài hạn
   của chính nó chưa được kiểm chứng. Đã ghi lại phương án giảm thiểu trong ADR-0002
   (đường thoát `serde-saphyr` thuần Rust).
