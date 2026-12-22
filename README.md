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

## بک‌آپ و بازیابی

بک‌آپ‌ها هرگز وارد Git نمی‌شوند (پوشه‌ی `backups/` در `.gitignore` است).
نسخه‌ی اصلی، یک فایل رمزنگاری‌شده با `age` در Google Drive است.

این جدول‌ها بک‌آپ گرفته می‌شوند:

- `translations` و `projects`: ترجمه‌ها و پروژه‌ها
- `users`: کاربران و نقش‌ها
- `translation_suggestions` و `project_suggestions`: پیشنهادهای مشارکت‌کننده‌ها
- `audit_log`: تاریخچه‌ی تصمیم‌ها

نسخه‌های کتاب (`versions`، `chapters`، `blocks`) بک‌آپ نمی‌شوند، چون `just import` دوباره آن‌ها را می‌سازد.
نشست‌ها (`sessions`) هم موقتی‌اند.

### یک‌بار راه‌اندازی

**۱. رمزنگاری (age)**

```bash
sudo apt install age
mkdir -p ~/.config/age
age-keygen -o ~/.config/age/trpl.key
chmod 600 ~/.config/age/trpl.key
echo "age1..." > scripts/age-recipients.txt   # کلید عمومی که age-keygen چاپ کرد
```

`~/.config/age/trpl.key` کلید خصوصی است. در Git و در Google Drive نگذار؛
یک کپی در password manager و یک کپی کاغذی نگه دار. بدون آن بازیابی ممکن نیست.

**۲. Google Drive (rclone)**

```bash
sudo apt install rclone
rclone config
```

- `n` (New remote)، نام: `trpl-backup`، نوع: `drive`
- `client_id` و `client_secret` را خالی بگذار (Enter)
- `scope`: گزینه‌ی **`drive.file`** (فقط فایل‌هایی که خود rclone می‌سازد).
  گزینه‌ی `drive` کل Drive را باز می‌کند و برای کار خودکار خطرناک است.
- بقیه‌ی سؤال‌ها را با Enter رد کن. برای تأیید با مرورگر `y` بزن و حساب Google را تأیید کن.

بررسی:

```bash
rclone mkdir trpl-backup:trpl-backups
rclone lsd trpl-backup:
```

توکن در `~/.config/rclone/rclone.conf` ذخیره می‌شود و مثل یک رمز است: وارد Git نشود،
و روی سرور جداگانه تنظیم شود (فایل را کپی نکن).

**۳. بک‌آپ روزانه‌ی خودکار (systemd)**

اسکریپت `scripts/backup-daily.sh` دیتابیس را می‌گیرد، رمزنگاری و آپلود می‌کند، فایل‌های
قدیمی‌تر از ۶۰ روز را پاک می‌کند و در پایان به healthchecks.io خبر می‌دهد.
فایل‌های نمونه‌ی تایمر در `scripts/systemd/` هستند:

```bash
mkdir -p ~/.config/systemd/user
cp scripts/systemd/trpl-backup.service scripts/systemd/trpl-backup.timer ~/.config/systemd/user/
# مسیر WorkingDirectory و PATH را در trpl-backup.service با مسیر خودت عوض کن
echo 'HEALTHCHECK_URL=https://hc-ping.com/...' > ~/.config/trpl-backup.env
chmod 600 ~/.config/trpl-backup.env
systemctl --user daemon-reload
systemctl --user enable --now trpl-backup.timer
systemctl --user list-timers trpl-backup.timer
```

اجرای آزمایشی و دیدن لاگ:

```bash
systemctl --user start trpl-backup.service
journalctl --user -u trpl-backup.service -n 40 --no-pager
```

اگر یک روز بک‌آپ انجام نشود، healthchecks.io ایمیل می‌فرستد.

### استفاده‌ی دستی

```bash
just backup-cloud   # رمزنگاری و آپلود
just backup         # فقط یک نسخه‌ی ساده روی همین کامپیوتر
```

### بازیابی روی دیتابیس تازه

```bash
docker compose up -d --wait
just migrate
just import
rclone copy trpl-backup:trpl-backups backups/ --include "*.age"
just restore-secure ~/.config/age/trpl.key backups/trpl-<زمان>.sql.age
```

بعد از وارد کردن داده‌ها، شمارنده‌ی `id` جدول‌ها هم درست می‌شود (`scripts/fix-sequences.sql`)،
تا رکورد جدید خطای «id تکراری» ندهد.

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

## ورود اضطراری مالک

ورود عادی همه (از جمله مالک) فقط با GitHub است. اگر GitHub یا تنظیم OAuth خراب شد:

1. در `.env` سرور بنویس `ALLOW_PASSWORD_LOGIN=true` و برنامه را دوباره اجرا کن.
2. به `/admin/emergency` برو و با ایمیل و رمز مالک وارد شو (این صفحه هیچ لینکی ندارد).
3. مشکل را درست کن، بعد دوباره `ALLOW_PASSWORD_LOGIN=false` و راه‌اندازی مجدد.

اگر حساب GitHub مالک را از دست دادی:

```bash
docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB"' <<'SQL'
UPDATE users SET github_id = NULL, github_login = NULL WHERE role = 'owner';
SQL
```

بعد `OWNER_GITHUB_ID` را روی شناسه‌ی عددی حساب جدید بگذار و با GitHub وارد شو.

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
