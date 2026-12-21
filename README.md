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

## بک‌آپ و بازیابی

`just backup` این جدول‌ها را در `backups/data.sql` ذخیره می‌کند:

- `translations`: ترجمه‌ها
- `projects`: پروژه‌ها

نسخه‌های کتاب (`versions`، `chapters`، `blocks`) بک‌آپ نمی‌شوند، چون `just import` دوباره می‌سازدشان.
کاربران و نشست‌ها هم بک‌آپ نمی‌شوند: ادمین اول از `ADMIN_EMAIL` و `ADMIN_PASSWORD` ساخته می‌شود.

```bash
just backup   # ساخت backups/data.sql
```

بازیابی روی دیتابیس جدید:

```bash
docker compose up -d --wait
just migrate
just import
just restore   # یا: just restore backups/data.sql
```

`just restore` بعد از وارد کردن داده‌ها، شمارنده‌ی `id` جدول `projects` را هم درست می‌کند تا پروژه‌ی جدید خطا ندهد.

## بررسی خودکار منبع اصلی

فایل `.github/workflows/upstream-check.yml` هر روز آخرین کامیت `main` مخزن
اصلی را می‌خواند. اگر برای آن کامیت هنوز issue نساخته باشد، issue با
برچسب `upstream-update` باز می‌کند و GitHub اعلان می‌دهد.
بعد از دیدن issue ، دستور `just import` را اجرا کنید و issue را ببندید.

## ساختار

- `crates/web`: سرور و صفحه‌ها
- `crates/core`: منطق تشخیص ترجمه‌های قدیمی
- `crates/importer`: ورود محتوا از مخزن اصلی

## منبع

متن اصلی: [rust-lang/book](https://github.com/rust-lang/book) با مجوز MIT یا Apache-2.0.
این ترجمه غیررسمی است.
