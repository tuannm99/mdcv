# Layout và vùng nội dung

Quyết định và ngữ pháp đầy đủ: [ADR-0007](adr/0007-region-syntax.md).

```markdown
# System Architecture

::: layout two-columns

::: left
- API Gateway
:::

::: right
Nội dung bên phải
:::
```

`::: layout <tên>` là một dòng, áp cho slide chứa nó. `::: <vùng>` mở vùng, `:::` đóng.
Dòng directive bắt đầu ở cột 0. Sai cú pháp thì build lỗi, kèm số dòng.

## Vùng của theme `default`

| Layout | Vùng (ngoài `title`) |
|---|---|
| `title`, `closing` | `subtitle` |
| `title-content` (mặc định) | `content` |
| `section-divider` | không có |
| `two-columns` | `left`, `right` |
| `three-columns` | `column-1`, `column-2`, `column-3` |
| `image-focus` | `picture` |
| `image-text` | `picture`, `text` |
| `code-focus` | `code` |
| `quote` (không có `title`) | `quote`, `attribution` |
| `comparison` | `left-title`, `left-content`, `right-title`, `right-content` |
| `architecture` | `diagram` |

Heading đầu slide vào `title`. Layout chỉ có một vùng nội dung thì không cần viết
`:::`; có từ hai vùng thì mọi nội dung phải nằm trong vùng.

Nếu layout không nhận được nội dung (layout hoặc vùng không tồn tại, có nội dung không
có chỗ), build vẫn thành công, in cảnh báo và giữ nguyên nội dung theo thứ tự nguồn:
PPTX dùng `title-content`, HTML xếp dọc.

## Khác nhau giữa hai output

- **PPTX:** mỗi vùng đặt đúng toạ độ của layout.
- **HTML:** chỉ slide có `:::` mới được xếp theo layout. Vùng chia hàng và cột theo toạ
  độ, bề rộng theo tỉ lệ, chiều cao theo nội dung; màn hình hẹp thì xếp dọc. Slide chỉ
  có `::: layout` mà không có vùng thì hiển thị như bình thường.
- `--layout` và `--slide-layout` chỉ áp dụng cho PPTX.

## Ảnh: `::: image`

```markdown
::: image
src: ./assets/architecture.png
width: 80%
align: center
fit: cover
ratio: 16:9
caption: System Architecture
:::
```

Thân khối là YAML. `src` bắt buộc; `alt`, `caption`, `width` (`1%`–`100%`), `align`
(`left`, `center`, `right`), `fit` (`contain` mặc định, `cover`) tuỳ chọn. `ratio` chỉ
dùng và bắt buộc với `cover`. Đặt được trong vùng. Khoá lạ hoặc giá trị sai là lỗi.
Xem [ADR-0008](adr/0008-image-notes-footer.md).
