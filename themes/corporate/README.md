# Theme `corporate`

Xanh dương, nhấn màu hổ phách.

![Xem trước bản HTML](preview.png)

- Font: Aptos Display, Aptos, Cascadia Code. Font không được nhúng; máy thiếu font sẽ thay bằng font khác.
- Layout: Giống `default`.

```sh
mdcv build examples/themes/preview.md --to pptx --theme corporate
```

Tạo theme riêng dựa trên theme này: thêm `extends: corporate` vào `theme.yaml` mới và chỉ
ghi phần muốn đổi.
