---
title: Visual regression deck
footer: Regression
---

::: layout title

# Visual regression

::: subtitle
Every construct on one deck
:::

---

# Text and lists

Plain, **bold**, *emphasis*, `code` and a [link](https://example.com).[^1]

1. First step
2. Second step
    - Nested detail
    - Another detail

> A quotation that stays inside its box.

[^1]: A footnote below the content.

::: notes
Notes must not appear on the slide.
:::

---

# Table

| Service | Requests | Errors |
|:--------|---------:|:------:|
| Gateway | 1200 | 3 |
| Billing | 85 | 0 |
| Search | 4310 | 12 |

---

# Code

```rust
fn main() {
    let regions = ["left", "right"];
    for region in regions {
        println!("{region}");
    }
}
```

---

::: layout two-columns

# Two columns

::: left
- API gateway
- Authentication
:::

::: right
- Database
- Cache
:::

---

::: layout comparison

# Comparison

::: left-title
Before
:::

::: left-content
Manual releases
:::

::: right-title
After
:::

::: right-content
Automated releases
:::

---

# Image

::: image
src: ./picture.png
width: 70%
align: center
fit: cover
ratio: 21:9
caption: A cropped picture
:::

---

::: background #0F172A

# A dark slide

> [!WARNING]
> Back up first, then read [the guide](https://example.com).

| Item | Count |
|------|------:|
| A    |     1 |

```rust
let x = "dark";
```
