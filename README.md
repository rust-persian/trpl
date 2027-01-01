# TRPL in Persian

[![Static Badge](https://img.shields.io/badge/Rust%20Edition-2024-blue?logo=rust)](https://rust-lang.org)
[![Static Badge](https://img.shields.io/badge/Rust-1.101+-blue?logo=rust)](https://rust-lang.org)
[![CI](https://github.com/rust-persian/trpl/actions/workflows/ci.yml/badge.svg)](https://github.com/rust-persian/trpl/actions/workflows/ci.yml)
[![Security audit](https://github.com/rust-persian/trpl/actions/workflows/audit.yml/badge.svg)](https://github.com/rust-persian/trpl/actions/workflows/audit.yml)
[![Check upstream](https://github.com/rust-persian/trpl/actions/workflows/upstream-check.yml/badge.svg)](https://github.com/rust-persian/trpl/actions/workflows/upstream-check.yml)

ترجمه فارسی کتاب The Rust Programming Language، همگام با مخزن اصلی.

## پیش‌نیازها

- [Rust](https://rust-lang.org): `v1.101+`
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

- بخش `crates/web`: سرور و صفحه‌ها
- بخش `crates/core`: منطق تشخیص ترجمه‌های قدیمی
- بخش `crates/importer`: ورود محتوا از مخزن اصلی
- بخش `crates/publisher`: کامیت تغییرات مشارکت کنندگان و ادمین ها توسط ربات در گیت هاب
- بخش `crates/entity`: مدل های پایگاه داده که توسط sea-orm تولید می شوند
- بخش `crates/migration`: مایگریشن های پایگاه داده که توسط sea-orm اجرا می شوند
- بخش `crates/translator`: ابزار کمک کننده به فرایند ترجمه توسط هوش مصنوعی

## ورود با GitHub (راه‌اندازی)

ورود به سایت با GitHub OAuth انجام می‌شود. هیچ دسترسی خاصی خواسته نمی‌شود،
فقط پروفایل عمومی خوانده می‌شود و توکن دسترسی دور ریخته می‌شود.

ورود با رمزعبور فقط راه اضطراری برای مالک است و پیش‌فرض خاموش است
(`ALLOW_PASSWORD_LOGIN`).

## ربات انتشار

تغییرات تاییدشده (ترجمه‌های بازبینی‌شده و پروژه‌ها) را برنامه `crates/publisher`
با GitHub App در دایرکتوری `content/` کامیت می‌کند.

```bash
just baseline            # پیش‌نمایش اولیه
just baseline --apply    # ذخیره اولیه کامیت ها
just publish             # پیش‌نمایش صف انتشار
just publish --apply     # ذخیره کامیت های صف
```

- ربات فقط به همین مخزن و فقط با `contents: write` دسترسی دارد.
- کلید خصوصی ربات (`.pem`) هرگز وارد مخزن نمی‌شود؛ مسیرش در `GITHUB_APP_KEY_PATH` است.
- نمونه اجرای خودکار هر 15 دقیقه در `scripts/systemd/` است.

## مشارکت و امنیت

- راهنمای مشارکت: [CONTRIBUTING.md](CONTRIBUTING.md)
- گزارش مشکل امنیتی: [SECURITY.md](SECURITY.md)

## مجوز و منبع

این پروژه ترجمه‌ی فارسی کتاب «The Rust Programming Language» است؛ کتاب اصلی
را Steve Klabnik، Carol Nichols و جامعه‌ی Rust نوشته‌اند
(<https://github.com/rust-lang/book>) و تحت مجوز MIT یا Apache-2.0 منتشر شده است.

کد و متن این مخزن (شامل ترجمه‌ها و پروژه‌های تمرینی) تحت یکی از دو مجوز
[Apache-2.0](LICENSE-APACHE) یا [MIT](LICENSE-MIT)، به انتخاب شما، در دسترس است.
هر مشارکتی که به این پروژه بفرستید، مگر خلاف آن را صریح بنویسید، تحت همین دو
مجوز منتشر می‌شود.
