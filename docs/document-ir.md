# Document IR

`mdcv_core::parse(&str)` trả về `Document`, không phụ thuộc renderer. Định nghĩa:
[crates/mdcv-core/src/ir/mod.rs](../crates/mdcv-core/src/ir/mod.rs).

```text
Document
├── metadata: title, theme, header, footer, slide_numbers, raw
└── slides[]
    ├── id, span, metadata { number, layout }
    ├── blocks[]          BlockNode { id, span, block }
    ├── footnotes[]       { number, blocks }
    └── speaker_notes[]
```

| Block | Ghi chú |
|---|---|
| `Heading`, `Paragraph`, `List`, `Blockquote`, `CodeBlock`, `Table`, `ThematicBreak` | |
| `Image` | ảnh Markdown đứng riêng |
| `Figure` | khối `::: image` |
| `MermaidDiagram` | giữ nguyên mã nguồn |
| `Region` | khối `::: <vùng>`, chỉ ở cấp ngoài cùng của slide |
| `Directive` | dự phòng; parser hiện không tạo ra |

Inline: `Text`, `Strong`, `Emphasis`, `Code`, `Link`, `Image`, `SoftBreak`, `HardBreak`,
`FootnoteReference`.

## Tính chất

- `id` cấp theo thứ tự parse: parse lại cùng nguồn cho cùng id. Sửa nguồn thì id đổi.
- `span` là khoảng byte trong nguồn.
- IR không chứa dữ liệu nhị phân; ảnh chỉ là đường dẫn như đã viết.
- Parser không đọc filesystem.
- Lỗi (`ParseError`): frontmatter sai, directive sai (kèm số dòng), bảng hỏng, lồng
  quá 100 cấp.

## Mở rộng

Thêm một loại block: thêm biến thể vào `Block`, sinh nó trong `parser/`, rồi trình
biên dịch sẽ chỉ ra mọi chỗ `match` trong các renderer cần xử lý. Renderer không biểu
diễn được thì phải **cảnh báo**, không bỏ âm thầm.

## Khác với đề xuất ban đầu

Không có `sections` song song với `slides`; IR chưa có API tuần tự hoá.
