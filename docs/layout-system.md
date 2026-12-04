# Layout

Layout là tập vùng chữ nhật trên slide, định nghĩa trong `layouts.yaml` của theme.

```yaml
extends: default            # tuỳ chọn
layouts:
  split:
    regions:
      - name: title
        x: 0.6              # inch, từ góc trên trái
        y: 0.4
        width: 12.1
        height: 1.0
      - name: main
        x: 0.6
        y: 1.7
        width: 8.0
        height: 5.0
        padding: 0.15       # tuỳ chọn
        align:              # tuỳ chọn: start, center, end
          horizontal: start
          vertical: center
      - name: aside
        x: 8.9
        y: 1.7
        width: 3.8
        height: 5.0
```

Dùng trong Markdown: `::: layout split`, rồi `::: main` và `::: aside`.

## Quy tắc

- Tên vùng không trùng; kích thước dương; vùng nằm trong slide. Vi phạm là lỗi.
- Hai vùng chồng nhau là cảnh báo.
- `extends` thêm layout của bộ cha và thay cả layout cùng tên. Vòng lặp hoặc thiếu cha
  là lỗi.
- Vùng tên `title` nhận heading đầu slide. Quy tắc gán nội dung: [regions.md](regions.md).
- Layout `title-content` phải có: là mặc định và dự phòng.

## Renderer

| | PPTX | HTML | DOCX |
|---|---|---|---|
| Toạ độ | đúng từng vùng | xếp thành hàng và cột; màn hẹp xếp dọc | bỏ qua, nội dung chảy |
| Chọn layout | `--slide-layout` > `::: layout` > `--layout` > mặc định | `::: layout` | không |
| Tràn | cảnh báo (ước lượng) | slide cao thêm | không áp dụng |

Layout không được chọn tự động theo nội dung. Layout 12 cái nhúng sẵn:
[themes/default/layouts.yaml](../themes/default/layouts.yaml).
