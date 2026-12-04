# Font

## Font hệ thống

`family` là tên font cài trên máy; `fallback` dùng cho HTML. mdcv **không kiểm tra** máy
có font đó không. Máy mở file thiếu font sẽ thay bằng font khác, có thể làm chữ tràn
vùng. Dùng font phổ biến (Arial, Georgia, Consolas...) nếu không kiểm soát được máy mở.

## Font đi kèm theme

```yaml
fonts:
  body:
    family: "Acme Sans"
    fallback: ["Arial", "sans-serif"]
    weight: normal
    files:
      - path: fonts/AcmeSans-Regular.woff2
        weight: "400"
        style: normal
      - path: fonts/AcmeSans-Bold.woff2
        weight: "700"
```

- Định dạng: WOFF2, WOFF, TTF, OTF. Tối đa 10 MiB mỗi file, phải nằm trong thư mục theme.
- **HTML:** sinh `@font-face`. File đơn nhúng font dạng data URI; `--assets` chép vào
  `assets/fonts/`.
- **DOCX:** nhúng file **TTF** (mỗi font một file cho thường, đậm, nghiêng, đậm
  nghiêng). WOFF, WOFF2, OTF không nhúng được: có cảnh báo. Font nhúng nguyên file,
  không cắt bớt ký tự.
- **PPTX:** chỉ ghi tên font, **không nhúng**; `mdcv build` cảnh báo. Máy mở file phải
  cài font. Định dạng nhúng của PowerPoint (EOT) chưa làm vì không kiểm chứng được ở
  đây.
- Theme nhúng sẵn trong binary không kèm file font.

## Bản quyền

Nhúng font vào HTML hay DOCX là phân phối lại font. Hãy chắc giấy phép cho phép. Với
DOCX, mdcv từ chối file có cờ `OS/2.fsType` cấm nhúng; với HTML không kiểm tra.
