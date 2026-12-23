# TRPL in Persian

ترجمه فارسی کتاب The Rust Programming Language، همگام با مخزن اصلی.

## پیش‌نیازها

- [Rust](https://rust-lang.org): `v1.100+`
- [Docker](https://docker.com)
- just
- bacon
- mprocs
- mdbook
- sea-orm-cli: `v2.0`

```bash
cargo install --locked just bacon mprocs
```
```bash
cargo install mdbook --locked --version 0.5.1
```
```bash
cargo install sea-orm-cli@^2.0
```

## اجرا

```bash
just dev     # http://localhost:3000
just check   # قالب‌بندی، لینت و تست
just stop    # توقف دیتابیس
```

## بررسی خودکار منبع اصلی

فایل `.github/workflows/upstream-check.yml` هر روز آخرین کامیت `main` مخزن
اصلی را می‌خواند. اگر برای آن کامیت هنوز issue نساخته باشد، issue با
برچسب `upstream-update` باز می‌کند و GitHub اعلان می‌دهد.
بعد از دیدن issue ، دستور `just import` را اجرا کنید و issue را ببندید.

## ساختار

- `crates/web`: سرور و صفحه‌ها
- `crates/core`: منطق تشخیص ترجمه‌های قدیمی
- `crates/importer`: ورود محتوا از مخزن اصلی

## مجوز و منبع

این پروژه ترجمه‌ی فارسی کتاب «The Rust Programming Language» است؛ کتاب اصلی
را Steve Klabnik، Carol Nichols و جامعه‌ی Rust نوشته‌اند
(<https://github.com/rust-lang/book>) و تحت مجوز MIT یا Apache-2.0 منتشر شده است.

کد و متن این مخزن (شامل ترجمه‌ها و پروژه‌های تمرینی) تحت یکی از دو مجوز
[Apache-2.0](LICENSE-APACHE) یا [MIT](LICENSE-MIT)، به انتخاب شما، در دسترس است.
هر مشارکتی که به این پروژه بفرستید، مگر خلاف آن را صریح بنویسید، تحت همین دو
مجوز منتشر می‌شود.
