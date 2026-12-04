# Thương hiệu riêng

Ví dụ chạy được: [examples/custom-brand](../examples/custom-brand/).

```sh
mdcv build examples/custom-brand/deck.md --to pptx
mdcv theme validate examples/custom-brand/themes/acme
```

## Các bước

1. `mdcv theme create acme` tạo `themes/acme/` kế thừa `default`.
2. Đổi màu và font trong `theme.yaml`.
3. Đặt logo vào thư mục theme và khai báo:

   ```yaml
   assets:
     logo: assets/logo.svg
   elements:
     logo:
       position: top-right   # top-left, top-right, bottom-left, bottom-right
       height: 0.35          # inch
   ```

4. Footer và header đặt trong frontmatter của tài liệu ([regions.md](regions.md)).
5. `mdcv theme validate ./themes/acme`.

## Logo xuất hiện ở đâu

| Định dạng | Vị trí |
|---|---|
| PPTX | Một ảnh trên slide master, mọi slide hiển thị; sửa hoặc xoá tại master |
| HTML | Góc mỗi slide |
| DOCX | Header (vị trí `top-*`) hoặc footer (`bottom-*`) của trang |

Logo không tự né nội dung. Vị trí `bottom-*` trùng dải footer và số slide; logo cao có
thể đè tiêu đề. Ảnh trang trí khác, ảnh nền và watermark chưa hỗ trợ.

Theme nhúng sẵn không chứa thương hiệu của bên thứ ba.
