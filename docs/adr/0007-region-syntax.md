# ADR-0007: Cú pháp layout và vùng nội dung trong Markdown

Trạng thái: Đã chấp nhận
Ngày: 2026-12-04

## Bối cảnh

Parser chưa có cú pháp gán nội dung vào vùng của layout. Vì vậy renderer chỉ điền được
vùng `title` và tối đa một vùng nội dung; `two-columns`, `three-columns`, `image-text`,
`quote`, `comparison` luôn bị fallback. `GUIDE.md` §9 đưa ví dụ cú pháp `:::` và yêu
cầu định nghĩa quy tắc parse cùng chẩn đoán cho directive sai.

## Ngữ pháp đề xuất

```markdown
# System Architecture

::: layout two-columns

::: left
- API Gateway
- Authentication
:::

::: right
Nội dung bất kỳ: đoạn văn, list, bảng, code, ảnh, Mermaid.
:::
```

| Dòng | Ý nghĩa |
|---|---|
| `::: layout <tên>` | Khai báo layout của slide hiện tại. Một dòng, **không** có dòng đóng |
| `::: <vùng>` | Mở một vùng |
| `:::` | Đóng vùng đang mở |

Quy tắc:

- Dòng directive phải bắt đầu ở cột 0. Thụt lề thì là văn bản thường.
- Dòng `:::` trong fenced code block hoặc HTML block không phải directive.
- Tên vùng và layout khớp `[a-z][a-z0-9-]*`.
- Không lồng vùng. `layout` là tên dành riêng; `notes`, `image` để dành cho sau.
- Mỗi slide tối đa một dòng `layout`, đặt ngoài mọi vùng.
- Mở cùng một vùng hai lần trên một slide: nội dung được nối theo thứ tự.

Không cần dòng trống quanh directive.

## Gán nội dung vào vùng

1. Heading đầu slide nằm ngoài mọi vùng vào vùng `title`, nếu layout có vùng đó.
2. Khối trong `::: x` vào vùng `x`.
3. Khối còn lại ngoài vùng: nếu layout chỉ có một vùng nội dung thì vào vùng đó (giữ
   hành vi hiện tại).

Thứ tự ưu tiên chọn layout: `--slide-layout` > `::: layout` > `--layout` >
`title-content`.

## Lỗi

| Tình huống | Xử lý |
|---|---|
| Vùng không đóng, `:::` thừa, vùng lồng nhau, `---` bên trong vùng | **Lỗi**, kèm số dòng |
| Tên sai định dạng, hai dòng `layout` trên một slide | **Lỗi**, kèm số dòng |
| Layout không tồn tại, vùng không có trong layout, khối ngoài vùng không có chỗ | Cảnh báo; **cả slide** fallback về `title-content`, nội dung theo thứ tự nguồn |

Lỗi cú pháp dừng build vì đoán ý sẽ làm nội dung sang nhầm chỗ. Vấn đề phụ thuộc theme
chỉ cảnh báo để một file vẫn build được với nhiều theme. Không trường hợp nào làm mất
nội dung.

## Cách parse

Viết như trên thì CommonMark gộp dòng `:::` vào đoạn văn hoặc mục list đứng trước.
Cách xử lý đề xuất:

1. Quét theo dòng, bỏ qua code và HTML block, ghi vị trí các dòng directive.
2. Thay mỗi dòng đó bằng thematic break `___`, đệm khoảng trắng **cho bằng độ dài**.
3. Parse cả tài liệu một lần; event `Rule` tại các vị trí đã ghi là ranh giới
   directive, không phải ranh giới slide.

Đã thử với `pulldown-cmark` 0.13: dòng thay thế ngắt đúng list, blockquote và bảng;
link tham chiếu vẫn phân giải trên toàn tài liệu; span giữ nguyên vị trí byte.

Phương án không chọn: parse riêng từng đoạn giữa các directive (làm hỏng link tham
chiếu); bắt người viết chèn dòng trống (dễ sai mà không báo).

## Thay đổi kéo theo

- IR: thêm layout vào `SlideMetadata`, thêm `Block::Region { name, body }`.
- `themes/default/layouts.yaml`: `two-columns`, `three-columns`, `image-text`,
  `comparison` **chưa có vùng `title`**, nên ví dụ của `GUIDE.md` không chạy được. Thêm
  vùng `title` và dời các vùng khác cho vừa.
- PPTX: bỏ giới hạn một vùng nội dung; mỗi vùng thành một placeholder.
- HTML: xếp vùng theo cột dựa trên toạ độ của layout; màn hình hẹp thì xếp dọc.
- Tương thích: file đang có dòng bắt đầu bằng `:::` sẽ đổi nghĩa.

## Chia bước

| Bước | Nội dung |
|---|---|
| R.1 | Parser, IR, lỗi cú pháp |
| R.2 | PPTX nhiều vùng, bổ sung layout |
| R.3 | HTML |

## Đã quyết (2026-12-04)

Duyệt theo đề xuất: `::: layout` là một dòng không có dòng đóng; lỗi cú pháp dừng
build; thêm vùng `title` vào bốn layout.

## Điều chỉnh khi triển khai

- `image` bị giữ riêng cho directive ảnh (`GUIDE.md` §10.5) nhưng `image-focus` và
  `image-text` lại có vùng tên `image`. Vùng đó đổi thành `picture`.
- PPTX không biến mỗi vùng thành placeholder: nội dung vùng vẫn là text box, ảnh và
  bảng đặt trong khung của vùng, như trước. Slide layout trong PowerPoint chỉ có
  placeholder cho tiêu đề.
- Quy tắc gán nội dung vào vùng nằm ở `mdcv-layout` (`assign`), dùng chung cho PPTX và
  HTML; `mdcv-layout` vì thế phụ thuộc `mdcv-core`.
