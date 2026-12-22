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

بک‌آپ‌ها هرگز وارد Git نمی‌شوند (پوشه‌ی `backups/` در `.gitignore` است).
نسخه‌ی اصلی، یک فایل رمزنگاری‌شده با `age` در یک فضای ابری جداست.

این جدول‌ها بک‌آپ گرفته می‌شوند:

- `translations` و `projects`: ترجمه‌ها و پروژه‌ها
- `users`: کاربران و نقش‌ها
- `translation_suggestions` و `project_suggestions`: پیشنهادهای مشارکت‌کننده‌ها
- `audit_log`: تاریخچه‌ی تصمیم‌ها

نسخه‌های کتاب (`versions`، `chapters`، `blocks`) بک‌آپ نمی‌شوند، چون `just import` دوباره آن‌ها را می‌سازد.
نشست‌ها (`sessions`) هم موقتی‌اند.

### یک‌بار راه‌اندازی

```bash
sudo apt install age rclone
age-keygen -o ~/.config/age/trpl.key   # کلید خصوصی: فقط در password manager و کاغذ، نه در Git یا فضای ابری
echo "age1..." > scripts/age-recipients.txt   # کلید عمومی که age-keygen چاپ کرد
rclone config   # یک remote به نام trpl-backup بسازید
```

### استفاده

```bash
just backup-cloud   # رمزنگاری و آپلود
just backup         # فقط یک نسخه‌ی ساده روی همین کامپیوتر
```

### بازیابی روی دیتابیس تازه

```bash
docker compose up -d --wait
just migrate
just import
just restore-secure ~/.config/age/trpl.key backups/trpl-<زمان>.sql.age
```

دستور بازیابی بعد از وارد کردن داده‌ها، شمارنده‌ی `id` جدول‌ها را هم درست می‌کند
(`scripts/fix-sequences.sql`) تا رکورد جدید خطای «id تکراری» ندهد.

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
