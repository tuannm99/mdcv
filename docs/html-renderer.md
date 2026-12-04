# Renderer HTML

```sh
mdcv build deck.md --to html                    # một file
mdcv build deck.md --to html --assets -o dist   # thư mục
```

| | Một file | `--assets` |
|---|---|---|
| Chia sẻ | gửi một file | phải gửi cả thư mục |
| Ảnh, font | data URI, tăng khoảng 33% | file riêng, trình duyệt cache được |
| CSS | nhúng | `assets/css/theme.css` |

## Có gì

- CSS variable sinh từ theme; `@font-face` và logo của theme.
- Cuộn như tài liệu, hoặc nút **Present** để trình chiếu (←, →, PageUp, PageDown, Home,
  End, Esc). Phím `n` hiện ghi chú.
- Tô màu cú pháp lúc build (`syntect`).
- Vùng layout xếp thành cột; màn hẹp hơn 720px xếp dọc. CSS in: mỗi slide một trang.

## Giới hạn

- Link `javascript:`, `vbscript:`, `data:` bị bỏ thành chữ thường, có cảnh báo. HTML
  nhúng trong Markdown được hiển thị như chữ.
- Nút điều khiển có thể che số slide ở góc dưới phải khi cuộn.
- Ghi chú thuyết trình nằm trong mã nguồn; dùng `--no-notes` khi chia sẻ.
- Chưa được kiểm tra trên nhiều trình duyệt, chưa kiểm tra khả năng tiếp cận.
