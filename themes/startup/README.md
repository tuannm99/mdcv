# Theme `startup`

Tím và hồng, chữ lớn.

![Xem trước bản HTML](preview.png)

- Font: Trebuchet MS, Consolas. Font không được nhúng; máy thiếu font sẽ thay bằng font khác.
- Layout: `title`, `section-divider` căn giữa.

```sh
mdcv build examples/themes/preview.md --to pptx --theme startup
```

Tạo theme riêng dựa trên theme này: thêm `extends: startup` vào `theme.yaml` mới và chỉ
ghi phần muốn đổi.
