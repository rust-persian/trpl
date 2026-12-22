--
-- PostgreSQL database dump
--

\restrict keHOebT8NWCqDYQu3cGSxFNHKFLDXJSGtlL8UmuaHdMTAPsFsz3WMcyZIBleIAP

-- Dumped from database version 19.0 (Debian 19.0-2.pgdg13+1)
-- Dumped by pg_dump version 19.0 (Debian 19.0-2.pgdg13+1)

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET transaction_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

--
-- Data for Name: projects; Type: TABLE DATA; Schema: public; Owner: amir404
--

INSERT INTO public.projects (id, slug, title, summary, difficulty, prerequisites, body, created_at, updated_at, crates) VALUES (1, 'bubble-sort-generic', 'مرتب‌سازی حبابی (Bubble Sort)', 'پیاده‌سازی گام‌به‌گام الگوریتم مرتب‌سازی حبابی به صورت جنریک برای انواع داده با بررسی چالش‌های قرض‌گرفتن در جابه‌جایی، تحلیل عملی پیچیدگی زمانی و تست‌های واحد و یکپارچه.', 'easy', 'ch01-01-installation.md
ch01-03-hello-cargo.md
ch03-01-variables-and-mutability.md
ch03-02-data-types.md
ch03-03-how-functions-work.md
ch03-05-control-flow.md
ch04-01-what-is-ownership.md
ch04-02-references-and-borrowing.md
ch04-03-slices.md
ch05-01-defining-structs.md
ch05-02-example-structs.md
ch11-01-writing-tests.md
ch11-02-running-tests.md', '## بخش ۱: مقدمه، هدف و مفاهیم نظری

### ۱.۱ چه می‌سازیم؟

در این پروژه دو چیز می‌سازیم:
- **کتابخانه ای** به نام `bubble_sort` که الگوریتم مرتب‌سازی حبابی را به چند شکل پیاده‌سازی می‌کند.
- **ابزار خط فرمانی** به نام `bubble-sort` که عددها را از آرگومان می‌گیرد، آن‌ها را مرتب می‌کند و آمار اجرای الگوریتم را چاپ می‌کند.

هدف دو چیز است:
- اول این‌که ، الگوریتم را با جزئیاتی یاد بگیریم که در کد واقعی و مصاحبه لازم است: شرط توقف زودهنگام (early exit)، پایداری (stability)، شمارش مقایسه و جابه‌جایی، و خطاهای مرزی.
- دوم این‌که ، از الگوریتمی ساده ، الگوهای اصلی Rust را یاد بگیریم: generic با trait bound و closure، مدیریت خطا با `Result` و `?`، جداسازی lib و bin، و تست در سه سطح.

API عمومی کتابخانه به این شکل است:

- `bubble_sort` برای هر slice از نوع‌هایی که `Ord` دارند.
- `bubble_sort_by` برای ترتیب دلخواه با closure.
- `bubble_sort_by_key` برای مرتب‌سازی بر اساس کلید، که پایداری را نشان می‌دهد.

**تصمیم طراحی:** همه‌ی این توابع `SortStats` برمی‌گردانند. اگر امضای توابع را در میانه‌ی راه عوض کنیم، تست‌ها و CLI هم باید تغییر کنند. با نوع بازگشتی ثابت، بخش‌های بعدی (CLI، بنچمارک، و الگوریتم‌های دیگر که بعداً اضافه می‌شوند) روی قراردادی مشترک کار می‌کنند.

### ۱.۲ خروجی نهایی

هدف این است که برنامه‌ی نهایی دقیقاً رفتار زیر را داشته باشد. دستور `cargo run` بعد از `--` آرگومان‌هایی می‌گیرد که به برنامه‌ی ما می‌رسند. اگر `--` نباشد، Cargo آن آرگومان‌ها را به عنوان آرگومان خودش تفسیر می‌کند.
```console
$ cargo run -- 5 3 8 1 3
sorted:      [1, 3, 3, 5, 8]
comparisons: 10
swaps:       6
passes:      4

$ cargo run -- --desc 5 3 8 1 3
sorted:      [8, 5, 3, 3, 1]
comparisons: 9
swaps:       3
passes:      3

$ cargo run -- 5 abc
error: invalid number: "abc"
$ echo $?
1
```

در خروجی بالا ، چند نکته هست که در بخش‌های بعدی باید دقیق اجرا شوند:

- خطای ورودی به `stderr` می‌رود، نه `stdout`. پیام خطا به کاربر نشان داده می‌شود، اما اگر خروجی را به فایل هدایت کنیم، فایل فقط نتیجه‌ی موفق درون خود دارد.
- کد خروج برنامه در حالت خطا `1` است. اگر از PowerShell استفاده می‌کنید، به‌جای `echo $?` باید `echo $LASTEXITCODE` وارد کنید.
- عدد `5` در ابتدای ورودی آیتم تکی است، نه تعداد آیتم ها!

### ۱.۳ ایده‌ی الگوریتم

اسم «حبابی» از این‌جاست که در هر گذر (pass)، بزرگ‌ترین آیتمِ مرتب‌نشده مثل حباب به انتهای آرایه می‌رسد. 

الگوریتم به شکل زیر کار می‌کند:
1. از ابتدای آرایه شروع کن و هر آیتم را با همسایه‌ی سمت راست خودش مقایسه کن.
2. اگر آیتم سمت چپ از آیتم سمت راست بزرگ‌تر باشد، آن دو را جابه‌جا کن (swap).
3. به انتهای بازه‌ی فعلی برس ؛ بزرگ‌ترین آیتم حالا در جای نهایی‌اش قرار دارد. این کار **گذر** (pass) محسوب می شود.
4. گذر بعدی را روی بازه‌ای انجام بده که یک آیتم کوچک‌تر است ؛ چون انتهای آرایه دیگر لازم نیست بررسی شود.
5. اگر در گذری هیچ جابه‌جایی‌ای (swap) رخ ندهد ، یعنی هیچ همسایه‌ای به ترتیب نادرست نیست ؛ پس آرایه مرتب است و الگوریتم باید همان‌جا متوقف شود. این توقف زودهنگام همان **early exit** است.

### ۱.۴ ردیابی دستی روی داده‌ی کوچک

داده‌ی ورودی همان داده‌ی نمونه است: `[5, 3, 8, 1, 3]` با `n = 5`. ردیف‌های جدول زیر ، مقایسه‌ی تک‌ به تک را نشان می‌دهد. مقایسه‌ی `a[i]` با `a[i+1]` انجام می‌شود، و اگر `a[i] > a[i+1]` باشد جابه‌جایی رخ می‌دهد.

| شماره‌ | گذر | مقایسه | نتیجه | آرایه بعد از مقایسه |
|---|---|---|---|---|
| 1 | 1 | 5 و 3 | 5 > 3، جابه‌جایی | `[3, 5, 8, 1, 3]` |
| 2 | 1 | 5 و 8 | 5 > 8؟ نه | `[3, 5, 8, 1, 3]` |
| 3 | 1 | 8 و 1 | 8 > 1، جابه‌جایی | `[3, 5, 1, 8, 3]` |
| 4 | 1 | 8 و 3 | 8 > 3، جابه‌جایی | `[3, 5, 1, 3, 8]` |
| 5 | 2 | 3 و 5 | 3 > 5؟ نه | `[3, 5, 1, 3, 8]` |
| 6 | 2 | 5 و 1 | 5 > 1، جابه‌جایی | `[3, 1, 5, 3, 8]` |
| 7 | 2 | 5 و 3 | 5 > 3، جابه‌جایی | `[3, 1, 3, 5, 8]` |
| 8 | 3 | 3 و 1 | 3 > 1، جابه‌جایی | `[1, 3, 3, 5, 8]` |
| 9 | 3 | 3 و 3 | 3 > 3؟ نه (برابر) | `[1, 3, 3, 5, 8]` |
| 10 | 4 | 1 و 3 | 1 > 3؟ نه ؛ گذر بدون جابه‌جایی : **توقف** | `[1, 3, 3, 5, 8]` |

از این ردیابی چند نتیجه به دست می‌آید:

- گذر 1 چهار مقایسه دارد (`i` از 0 تا 3)، گذر 2 سه مقایسه، گذر 3 دو مقایسه و گذر 4 یک مقایسه. بازه هر گذر یکی کوچک‌تر می‌شود.
- تعداد کل مقایسه‌ها: `4 + 3 + 2 + 1 = 10`.
- تعداد جابه‌جایی‌ها: 6.
- تعداد گذرها: 4. گذر چهارم هیچ جابه‌جایی (swap) ندارد ، ولی باز هم گذر محسوب می‌شود ؛ چون همان گذر است که توقف را ممکن می‌کند.

> نکته: در **حالت نزولی** (`--desc`) ، شرط جابه‌جایی را برعکس می‌کنیم ؛ یعنی وقتی `a[i] < a[i+1]` (سمت راست بزرگتر از سمت چپ) باشد ، جابه‌جا می‌کنیم.

> هشدار: تعریف «گذر» در این پروژه اهمیت زیادی دارد. گذری که هیچ جابه‌جایی ندارد هم حساب می‌شود، چون تشخیص توقف با همان گذر انجام می‌شود.

### ۱.5 پیچیدگی زمانی و فضایی

الگوریتم در مدل مقایسه‌ای سنجیده می‌شود، یعنی تعداد مقایسه‌ها و جابه‌جایی‌ها. دلیل هر مورد:
- **بهترین حالت:** یک گذر کامل با `n − 1` مقایسه انجام می‌شود ؛ هیچ جابه‌جایی‌ای نیست و توقف می‌کند. بدون early exit، حتی روی آرایه‌ی مرتب، الگوریتم `n(n − 1)/2` مقایسه انجام می‌داد. بنابراین پیچیدگی زمانی برابر با `O(n)` ، در بهترین حالت ممکن **فقط** با early exit ممکن است.
- **بدترین حالت:** وقتی آرایه معکوس است، کوچک‌ترین آیتم در انتهای آرایه است و هر گذر فقط یک‌ قدم آن را به چپ می‌برد. برای این‌که به ابتدا برسد باید از `n − 1` عنصر بزرگ‌تر عبور کند. مجموع مقایسه‌ها `(n−1) + (n−2) + … + 1 = n(n−1)/2` است. بنابراین پیچیدگی زمانی آن برابر با `O(n²)` است.
- **میانگین:** هر جفت آیتم با احتمال حدود ½ وارونه است، پس تعداد میانگین جابه‌جایی‌ها `½ · n(n−1)/2 = n(n−1)/4` می باشد ؛ بنابراین ، پیچیدگی زمانی آن برابر با `O(n²)` است.
- **پیچیدگی فضایی:** فقط چند اندیس و flag داریم، و هیچ بازگشتی (recursion) نداریم. پس حافظه‌ی اضافی ثابت است (`O(1)`).

> نکته: هزینه‌ی هر مقایسه به نوع داده نیز بستگی دارد. مقایسه‌ی دو `String` بسته به طول رشته‌ها زمان می‌برد، پس «تعداد مقایسه» با «زمان واقعی» یکسان نیست. 
> 
> برای داده‌ی بزرگ‌تر، عدد `n = 100000` یعنی حدود `5 × 10⁹` مقایسه، که زمان‌بر است.

### ۱.6 کاربرد واقعی، محدودیت‌ها و دام‌های رایج

#### کاربرد واقعی

امروزه تقریباً هیچ کدی برای داده‌ی واقعی از bubble sort استفاده نمی‌کند. Wikipedia آن را «عمدتاً ابزار آموزشی» می‌داند ([Wikipedia](https://en.wikipedia.org/wiki/Cocktail_shaker_sort)). 

منبع دیگری می‌گوید برای مجموعه‌های بزرگ باید از آن پرهیز کرد و insertion sort، که پیچیدگی‌اش بیشتر نیست، معمولاً سریع‌تر است ([CodeDocs](https://codedocs.org/what-is/bubble-sort)). 

پیاده‌سازی‌های خوب quicksort هم برای slice های کوچک به insertion sort سوئیچ می‌کنند ([Nick Nash](https://nicknash.me/2012/10/12/knuths-wisdom/)).

> **چرا با وجود موارد بالا از bubble sort استفاده می کنیم؟** چون الگوریتمی ساده است که روی آن می‌توان تمام ابزارهای Rust را بدون پیچیدگی الگوریتمی تمرین کرد (هدفِ تمرینی و آموزشی خوبی است!). 
>
> همچنین تحلیل پایداری، early exit و شمارش عملیات، همان مهارت‌هایی است که در ارزیابی الگوریتم‌های واقعی به کار می‌آیند. وقتی این پایه را داشته باشید، اضافه‌کردن insertion sort یا cocktail sort به کتابخانه ، کار کوچکی خواهد بود.

#### محدودیت سخت‌افزاری

آزمایش‌های Nick Nash نشان می‌دهند که bubble sort برای پیش‌بینی شاخه‌ها (branch prediction) سخت است و به همین دلیل روی CPU مدرن ، کند اجرا می‌شود ([Nick Nash](https://nicknash.me/2012/10/12/knuths-wisdom/)).

#### دام‌های رایج

> هشدار: عملگر `>=` به‌جای `>` ، پایداری را از بین می‌برد و جابه‌جایی‌های بی‌دلیل ایجاد می‌کند. ([masteringalgorithms](https://masteringalgorithms.com/chapters/bubble-sort.html))

> هشدار: در Rust، `n - 1` برای `usize` وقتی `n = 0` باشد دچار underflow می‌شود. در حالت debug برنامه panic می‌کند و در حالت release مقدار بزرگ اشتباهی می‌گیرد. 
>
> برای جلوگیری از این خطا، بازه‌ی گذرها را با `(1..n).rev()` می‌نویسیم، چون این بازه برای `n = 0` خالی است و نیازی به تفریق نیست.

> هشدار: `f64` پیاده‌سازی `Ord` ندارد، چون `NaN` قانون بازتابی را نقض می‌کند. مستندات `slice::sort` هم می‌گوید اگر `Ord` یک total order نباشد، ممکن است panic کند ([Rust std](https://doc.rust-lang.org/stable/src/alloc/slice.rs.html)). برای اعداد اعشاری از `total_cmp` در `bubble_sort_by` استفاده می‌کنیم.

> نکته: بدون early exit، بهترین حالت هم O(n²) می‌شود. این خطا در کدهای واقعی زیاد دیده می‌شود، و تست «آرایه‌ی مرتب فقط یک گذر دارد» این را درنظر می‌گیرد.

## بخش ۲: راه‌اندازی پروژه و اسکلت ماژول‌ها

### ۲.1 هدف این بخش

در این بخش فقط **اسکلت** پروژه را می‌سازیم:

- پوشه و `Cargo.toml` با edition 2024.
- همه‌ی فایل‌های `src` با امضای نهایی توابع و نوع‌ها.
- بدنه‌ی توابع الگوریتمی و تجزیه‌ی ورودی با `todo!()`.

بعد از این بخش، پروژه کامپایل می‌شود، اما هنوز هیچ کاری نمی‌کند. این کار عمدی است. امضاها را اول قفل می‌کنیم، تا در بخش‌های ۳ تا ۷ هر قابلیت را با TDD به آن امضا وصل کنیم و قرارداد بین بخش‌ها تغییر نکند.

### ۲.2 ساخت پروژه

دستور `cargo new` پوشه‌ی پروژه را می‌سازد. با توجه به فصل [سلام ، کارگو!](/book/ch01-03-hello-cargo.html) ، این دستور `Cargo.toml` و `src/main.rs` ایجاد می‌کند. اگر `git` نصب باشد، مخزن `git` هم می‌سازد.

ما فلگ `--lib` را **وارد نمی کنیم**، چون پروژه هم کتابخانه دارد و هم باینری. `src/lib.rs` را بعداً دستی اضافه می‌کنیم. Cargo خودش هر دو هدف (target) را پیدا می‌کند.

```sh
cargo new bubble-sort
cd bubble-sort
```

### ۲.3 فایل `Cargo.toml`

فایل `Cargo.toml` تنظیمات پکیج است. دستور `cargo new` مقداری از این فایل را خودش می‌نویسد، اما ما آن را کامل و صریح می‌کنیم. دلیل‌ها:

- `edition = "2024"`: edition یک «نسخه‌ی زبان» است که اجازه می‌دهد تغییرات ناسازگار را بدون شکستن کدهای قدیمی‌تر وارد کنیم. [پیوست E: Editions](https://doc.rust-lang.org/book/appendix-05-editions.html) این مفهوم را توضیح می‌دهد.
- `rust-version = "1.85"`: حداقل نسخه‌ی کامپایلر را مشخص می‌کند. اگر کسی نسخه‌ی قدیمی‌تر داشته باشد، Cargo پیام واضح می‌دهد، به‌جای این‌که خطای مبهم کامپایل بدهد.
- `[dependencies]` خالی: صریحاً نشان می‌دهد که این پروژه هیچ crate بیرونی ندارد.

فایل را با این محتوا جایگزین کن:

```toml
[package]
name = "bubble-sort"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"
description = "الگوریتم مرتب‌سازی حبابی به‌عنوان کتابخانه و ابزار خط فرمان"

[dependencies]
```

> نکته: اگر `cargo new` برای تو `edition = "2024"` نساخته بود، همین فایل بالا را جایگزین کن. نسخه‌های جدید Cargo معمولاً edition جدید را پیش‌فرض می‌گذارند، اما نباید به آن تکیه کنیم.

### ۲.۵ ساختار پوشه‌ها

[فصل ۷: Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html) توضیح می‌دهد که یک package می‌تواند یک crate کتابخانه (`src/lib.rs`) و چند crate باینری داشته باشد. وقتی هر دو فایل `src/lib.rs` و `src/main.rs` وجود داشته باشند، دو crate با نام package ساخته می‌شود: یکی کتابخانه با نام `bubble_sort` و یکی باینری با نام `bubble-sort`.

ساختار نهایی بعد از این بخش:

```text
bubble-sort/
├── Cargo.toml
├── .gitignore      # ساخته‌شده توسط cargo (شامل /target)
└── src/
    ├── lib.rs      # ماژول‌ها و API عمومی کتابخانه
    ├── bubble.rs   # الگوریتم‌های مرتب‌سازی
    ├── stats.rs    # نوع آمار SortStats
    ├── input.rs    # تجزیه‌ی آرگومان‌های خط فرمان (فقط باینری)
    └── main.rs     # نقطه‌ی ورود برنامه
```

پوشه‌ی `tests/` را در بخش ۷ می‌سازیم. اگر الان یک فایل خالی بسازیم، `cargo test` هشدار یا رفتار غیرمنتظره نشان نمی‌دهد، اما خالی‌بودنش هم فایده‌ای ندارد.

### ۲.۶ فایل `src/stats.rs`

این فایل **منطق** ندارد؛ فقط یک نوع داده است. پس آن را کامل می‌نویسیم، نه اسکلت.

`SortStats` آماری است که همه‌ی الگوریتم‌ها برمی‌گردانند. اگر بعداً الگوریتم جدیدی اضافه کنیم، باید همین نوع را برگرداند. CLI و بنچمارک فقط همین شکل را می‌بینند و تغییری در آن‌ها لازم نیست.

برای تعریف نوع از `struct` استفاده می‌کنیم ([فصل ۵: Using Structs](https://doc.rust-lang.org/book/ch05-00-structs.html)). فیلدها `pub` هستند تا از بیرون کتابخانه قابل خواندن باشند. `pub` یعنی «قابل‌دیدن از بیرون ماژول»، و جزئیات آن در [فصل ۷](https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html) آمده است.

خط `#[derive(...)]` یک attribute است که پیاده‌سازی trait های استاندارد را خودکار می‌سازد:

- `Debug`: برای چاپ با `{:?}` در تست‌ها و خطایابی.
- `Default`: ساختن آمار با همه‌ی مقادیر صفر، با `SortStats::default()`. در بخش ۴ به آن نیاز داریم.
- `Clone` و `Copy`: چون هر سه فیلد از نوع `usize` هستند، کپی‌کردن ارزان است. `Copy` یعنی مقدار با انتقال مالکیت از بین نمی‌رود. مالکیت در [فصل ۴](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html) توضیح داده شده است.
- `PartialEq` و `Eq`: برای `assert_eq!` در تست‌ها.

```rust
/// آماری که هر الگوریتم مرتب‌سازی پس از اجرا برمی‌گرداند.
///
/// این نوع عمداً ساده است. CLI، بنچمارک و الگوریتم‌های آینده
/// همگی روی همین سه عدد توافق دارند.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SortStats {
    /// تعداد گذرهای کامل. گذری که هیچ جابه‌جایی ندارد هم حساب می‌شود،
    /// چون همان گذر است که توقف زودهنگام را فعال می‌کند.
    pub passes: usize,
    /// تعداد مقایسه‌ی دو عنصر همسایه.
    pub comparisons: usize,
    /// تعداد جابه‌جایی دو عنصر.
    pub swaps: usize,
}
```

> هشدار: در بخش ۱ گفتیم که گذر بدون جابه‌جایی هم شمرده می‌شود. اگر آن را نشماریم، برای داده‌ی نمونه `passes` برابر ۳ می‌شود، نه ۴. این قرارداد را در بخش ۴ با تست قفل می‌کنیم.

### ۲.۷ فایل `src/bubble.rs`

این فایل جایی است که الگوریتم‌ها زندگی می‌کنند. الان فقط امضاها را می‌نویسیم. بدنه‌ها `todo!()` هستند. این ماکرو از کتابخانه‌ی استاندارد است و هنگام اجرا panic می‌کند با پیام `not yet implemented`. یعنی اگر کسی الان تابع را صدا بزند، برنامه متوقف می‌شود. این همان نقطه‌ی شروع TDD است: در بخش ۳ اول تست می‌نویسیم، تست قرمز می‌شود، و بعد بدنه را پر می‌کنیم.

سه امضا را به ترتیب توضیح می‌دهم:

**`bubble_sort<T: Ord>(items: &mut [T])`:**

- `items: &mut [T]` یک **reference قابل تغییر به slice** است. slice یک نمای بدون مالکیت از بخشی از آرایه است ([فصل ۴: Slices](https://doc.rust-lang.org/book/ch04-03-slices.html)). مرتب‌سازی درجا یعنی همین نمای قابل تغییر را مستقیم عوض می‌کنیم، بدون ساختن آرایه‌ی جدید.
- `T: Ord` یک **trait bound** است. یعنی `T` هر نوعی می‌تواند باشد، به شرطی که trait `Ord` را پیاده‌سازی کرده باشد، یعنی مقایسه‌ی کل (total order) داشته باشد. این ایده در [فصل ۱۰: Generic Types, Traits, and Lifetimes](https://doc.rust-lang.org/book/ch10-00-generics.html) آمده است. نوع‌های معمولی مثل `i64`، `String` و `char` این trait را دارند، ولی `f64` ندارد، چون `NaN` قانون مقایسه‌ی کل را نقض می‌کند.
- خروجی `SortStats` است، یعنی آمار اجرا.

**`bubble_sort_by<T, F>(items, compare)`:**

- `F: FnMut(&T, &T) -> Ordering` یعنی `compare` یک closure است که دو reference می‌گیرد و `Ordering` برمی‌گرداند. `Ordering` یکی از سه مقدار `Less`، `Equal` یا `Greater` است و در کتابخانه‌ی استاندارد قرار دارد.
- `FnMut` (و نه `Fn`) یعنی closure می‌تواند متغیرهای بیرونی خودش را تغییر دهد، مثلاً یک شمارنده. این‌که چرا این انتخاب مهم است را در بخش ۵ توضیح می‌دهیم. closure ها و سه trait آن‌ها (`Fn`، `FnMut`، `FnOnce`) در [فصل ۱۳: Iterators and Closures](https://doc.rust-lang.org/book/ch13-00-functional-features.html) آمده‌اند.

**`bubble_sort_by_key<T, K, F>(items, key)`:**

- `F: FnMut(&T) -> K` یک closure است که از هر عنصر یک کلید می‌گیرد.
- `K: Ord` نوع کلید است و باید قابل مقایسه باشد.
- این تابع پایداری را نشان می‌دهد، چون عناصری با کلید برابر ترتیب نسبی‌شان را حفظ می‌کنند.

> نکته: در `bubble_sort_by_key` کلید را **در هر مقایسه** دوباره حساب می‌کنیم. اگر کلیدسازی سنگین باشد، این هزینه مهم است. برای داده‌ی بزرگ بهتر است کلیدها یک بار محاسبه و ذخیره شوند. این را در بخش ۵ و تمرین‌ها دوباره می‌آوریم.

```rust
use std::cmp::Ordering;

use crate::stats::SortStats;

/// مرتب‌سازی حبابی روی یک slice با ترتیب طبیعی `Ord`.
///
/// نتیجه‌ی مرتب‌شده در خود `items` نوشته می‌شود و آمار اجرا برگردانده می‌شود.
///
/// هنوز پیاده‌سازی نشده است. در بخش ۳ با TDD کامل می‌شود.
pub fn bubble_sort<T: Ord>(items: &mut [T]) -> SortStats {
    todo!()
}

/// مرتب‌سازی حبابی با یک تابع مقایسه‌ی دلخواه.
///
/// `compare` دو عنصر را می‌گیرد و مشخص می‌کند کدام باید جلوتر باشد.
///
/// هنوز پیاده‌سازی نشده است. در بخش ۵ کامل می‌شود.
pub fn bubble_sort_by<T, F>(items: &mut [T], compare: F) -> SortStats
where
    F: FnMut(&T, &T) -> Ordering,
{
    todo!()
}

/// مرتب‌سازی حبابی بر اساس کلیدی که `key` از هر عنصر می‌سازد.
///
/// این تابع پایدار است: عناصر با کلید برابر ترتیب اولیه‌ی خود را حفظ می‌کنند.
///
/// هنوز پیاده‌سازی نشده است. در بخش ۵ کامل می‌شود.
pub fn bubble_sort_by_key<T, K, F>(items: &mut [T], key: F) -> SortStats
where
    K: Ord,
    F: FnMut(&T) -> K,
{
    todo!()
}
```

### ۲.۸ فایل `src/lib.rs`

`lib.rs` ریشه‌ی کتابخانه است. در این فایل دو کار انجام می‌دهیم:

1. ماژول‌های داخلی را تعریف می‌کنیم (`mod bubble;` و `mod stats;`).
2. فقط چیزهایی را که می‌خواهیم عمومی باشند، با `pub use` بیرون می‌دهیم.

دقت کن که `mod bubble;` بدون `pub` است. یعنی کاربر کتابخانه نمی‌تواند `bubble_sort::bubble::bubble_sort` را صدا بزند. فقط مسیر `bubble_sort::bubble_sort` در دسترس است. این یک تصمیم مقیاس‌پذیری است: بعداً می‌توانیم فایل‌ها را بازسازی کنیم، مثلاً `bubble.rs` را به پوشه‌ی `sorts/` ببریم، بدون این‌که کاربران کتابخانه چیزی متوجه شوند.

`pub use` یک **re-export** است: یک نام را از مسیر داخلی به مسیر عمومی می‌آورد. جزئیات آن در [فصل ۷: bringing paths into scope with the use keyword](https://doc.rust-lang.org/book/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html) آمده است.

> نکته: در `lib.rs` هیچ منطق الگوریتمی نمی‌نویسیم. این فایل فقط «ویترین» کتابخانه است. برای افزودن الگوریتم جدید (مثلاً `insertion_sort`) فقط یک فایل جدید و یک خط `pub use` اضافه می‌شود.

درباره‌ی مستندات: خط‌های `//!` در ابتدای فایل مستندات **کل crate** هستند و با `cargo doc` ساخته می‌شوند.

```rust
//! کتابخانه‌ی `bubble_sort`: الگوریتم مرتب‌سازی حبابی با شمارنده‌ی عملیات.
//!
//! این کتابخانه هیچ وابستگی بیرونی ندارد و فقط از کتابخانه‌ی استاندارد استفاده می‌کند.
//! همه‌ی الگوریتم‌ها `SortStats` را برمی‌گردانند، تا ابزارهای بیرونی
//! (مثل CLI یا بنچمارک) بدون تغییر کار کنند.

mod bubble;
mod stats;

pub use bubble::{bubble_sort, bubble_sort_by, bubble_sort_by_key};
pub use stats::SortStats;
```

### ۲.۹ فایل `src/input.rs`

این فایل مسئول تبدیل آرگومان‌های متنی خط فرمان به تنظیمات برنامه است. دلیل قرار گرفتن آن در **باینری** و نه کتابخانه:

- تجزیه‌ی آرگومان‌ها فقط به CLI مربوط است. کتابخانه نباید از ساختار آرگومان‌های برنامه‌ی ما خبر داشته باشد.
- اگر بعداً ورودی از فایل یا `stdin` بیاید، فقط این فایل و `main.rs` تغییر می‌کنند.

در این فایل سه چیز تعریف می‌کنیم:

**`InputError`:** یک `enum` است که همه‌ی خطاهای ممکن را به‌صورت یک نوع بیان می‌کند. [فصل ۶: Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html) enum و `match` را توضیح می‌دهد. variant `InvalidNumber(String)` مقدار خطاساز را هم نگه می‌دارد تا پیام خطا بتواند آن را نشان دهد. در بخش ۶ این enum را با `Display` و `std::error::Error` کامل می‌کنیم.

**`Config`:** یک struct است که نتیجه‌ی تجزیه را نگه می‌دارد: یک پرچم برای نزولی بودن و لیست عددها. نوع `Vec<i64>` را به‌خاطر این انتخاب کرده‌ایم که عدد منفی هم قبول شود. `Vec` را در [فصل ۸: Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html) می‌بینیم.

**`parse_args`:** تابعی است که هر چیزی را که بتوان به iterator از `String` تبدیل کرد، می‌گیرد. `IntoIterator<Item = String>` یعنی ورودی می‌تواند `std::env::args().skip(1)` باشد، یا یک `Vec<String>` در تست. این کار باعث می‌شود تجزیه بدون متغیر محیطی واقعی قابل تست باشد. iterator ها در [فصل ۱۳](https://doc.rust-lang.org/book/ch13-02-iterators.html) آمده‌اند.

خروجی `Result<Config, InputError>` است. `Result` مفهوم «موفقیت یا خطا» را بیان می‌کند و در [فصل ۹: Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html) توضیح داده شده است.

```rust
//! تبدیل آرگومان‌های خط فرمان به تنظیمات برنامه.
//!
//! این ماژول فقط در باینری استفاده می‌شود و عمداً داخل کتابخانه نیست.

/// خطاهایی که هنگام خواندن ورودی ممکن است رخ دهند.
#[derive(Debug, PartialEq, Eq)]
pub enum InputError {
    /// هیچ عددی به برنامه داده نشده است.
    NoNumbers,
    /// یکی از آرگومان‌ها عدد صحیح معتبر نیست. متن خطاساز در خود خطا نگه داشته می‌شود.
    InvalidNumber(String),
}

/// تنظیمات اجرای برنامه که از آرگومان‌های خط فرمان ساخته می‌شود.
#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    /// اگر `true` باشد مرتب‌سازی نزولی است (پرچم `--desc`).
    pub descending: bool,
    /// عددهایی که باید مرتب شوند.
    pub numbers: Vec<i64>,
}

/// آرگومان‌های خط فرمان (بدون نام برنامه) را تجزیه می‌کند.
///
/// هنوز پیاده‌سازی نشده است. در بخش ۶ با TDD کامل می‌شود.
pub fn parse_args<I>(args: I) -> Result<Config, InputError>
where
    I: IntoIterator<Item = String>,
{
    todo!()
}
```

### ۲.۱۰ فایل `src/main.rs`

`main.rs` نقطه‌ی ورود برنامه است. الان فقط دو کار دارد: اعلام ماژول `input` و تابع `main` با `todo!()`.

`mod input;` به Rust می‌گوید که محتوای ماژول را از فایل `src/input.rs` بخواند ([فصل ۷: Separating Modules into Different Files](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html)). بدون این خط، `input.rs` اصلاً کامپایل نمی‌شود.

`fn main()` بدون مقدار برگشتی یعنی برنامه با کد خروج `0` تمام می‌شود، مگر panic کند. در بخش ۷ آن را به `std::process::ExitCode` تبدیل می‌کنیم تا خطای ورودی کد خروج `1` بدهد.

```rust
mod input;

fn main() {
    todo!()
}
```

### ۲.۱۱ بررسی کامپایل

قبل از اجرای `cargo check`، کد را با `cargo fmt` قالب‌بندی کن. این ابزار استاندارد Rust است و کد را طبق یک سبک یکنواخت می‌نویسد.

```sh
cargo fmt
cargo check
```

`cargo check` کد را کامپایل می‌کند، ولی باینری تولید نمی‌کند. برای بررسی سریع خوب است.

```console
$ cargo check
    Checking bubble-sort v0.1.0
warning: unused variable: `items`
warning: unused variable: `compare`
warning: unused variable: `key`
...
warning: `bubble-sort` (lib) generated 5 warnings
...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.xx s
```

هشدارها طبیعی هستند و دو دسته دارند:

- **`unused variable`** در کتابخانه: چون بدنه‌ی توابع `todo!()` است، پارامترها استفاده نمی‌شوند. در بخش‌های ۳ تا ۵ این هشدارها ناپدید می‌شوند.
- **`dead_code`** در باینری: چون `main` هنوز چیزی را صدا نمی‌زند، `parse_args`، `Config` و variant های `InputError` استفاده نشده‌اند. در بخش ۷ این هشدارها هم ناپدید می‌شوند.

> هشدار: هیچ‌کدام از این هشدارها را با `#[allow(...)]` خاموش نکن. این کار باعث می‌شود وقتی واقعاً مشکلی پیش آمد، آن را نبینی. هشدارها موقتی‌اند و با پیشرفت پروژه خودشان حل می‌شوند.

حالا `cargo test` را اجرا کن. هنوز تستی نداریم، پس باید بدون خطا تمام شود:

```console
$ cargo test
   Compiling bubble-sort v0.1.0
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.xx s
     Running unittests src/lib.rs (target/debug/deps/bubble_sort-...)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/bubble_sort-...)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests bubble_sort

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

این خروجی یعنی کامپایل کار می‌کند، و بخش‌های بعد از یک پایه‌ی مطمئن شروع می‌شوند.

### ۲.۱۲ قرارداد API تا این لحظه

جدول زیر امضاهایی است که از این بخش به بعد **قفل** هستند. اگر در بخش‌های بعد بخواهیم یکی را تغییر دهیم، باید صریحاً بگوییم و تست‌ها و CLI را هم به‌روز کنیم.

| نام | نوع | وضعیت الان | در کدام بخش کامل می‌شود |
|---|---|---|---|
| `bubble_sort` | `fn(&mut [T]) -> SortStats` با `T: Ord` | `todo!()` | بخش ۳ (ترتیب) و بخش ۴ (شمارنده‌ها) |
| `bubble_sort_by` | `fn(&mut [T], F) -> SortStats` با `F: FnMut(&T,&T)->Ordering` | `todo!()` | بخش ۵ |
| `bubble_sort_by_key` | `fn(&mut [T], F) -> SortStats` با `K: Ord` و `F: FnMut(&T)->K` | `todo!()` | بخش ۵ |
| `SortStats` | struct با `passes`، `comparisons`، `swaps` | کامل | همین بخش (ثابت) |
| `InputError` | enum با `NoNumbers`، `InvalidNumber(String)` | تعریف شده | بخش ۶ (`Display` و `Error`) |
| `Config` | struct با `descending`، `numbers` | تعریف شده | بخش ۶ |
| `parse_args` | `fn(I) -> Result<Config, InputError>` | `todo!()` | بخش ۶ |
| `main` | `fn()` | `todo!()` | بخش ۷ |

**چرا این‌طور طراحی کردیم؟** چند تصمیم مهم:

- **شمارنده‌ها از ابتدا در امضا هستند.** اگر بعداً بخواهیم `SortStats` را به تابع اضافه کنیم، همه‌ی تست‌های بخش ۳ باید تغییر کنند. با داشتن `SortStats` از الان، بخش ۳ فقط داده‌ها را تست می‌کند و بخش ۴ شمارنده‌ها را اضافه می‌کند.
- **جزئیات داخلی پنهان است.** `mod bubble` و `mod stats` عمومی نیستند. هر تغییری در ساختار فایل‌ها داخل کتابخانه می‌ماند.
- **ورودی با `IntoIterator` گرفته می‌شود.** تست‌ها و CLI هر دو از یک تابع استفاده می‌کنند، بدون این‌که به محیط واقعی وابسته باشند.

### ۲.۱۳ بخش بعدی

بخش ۳ الگوریتم پایه را با TDD می‌سازد. در آن بخش:

- تست‌های `bubble_sort` را برای حالت‌های مرزی می‌نویسیم: slice خالی، یک عنصر، عناصر تکراری، ورودی مرتب و ورودی معکوس.
- اجرای تست‌ها را با خروجی **قرمز** نشان می‌دهم.
- بدنه‌ی `bubble_sort` را با حلقه‌ی تودرتو و `(1..n).rev()` پر می‌کنیم، و دلیل استفاده از این بازه را در همان بخش توضیح می‌دهم.
- خروجی **سبز** را نشان می‌دهم.

در بخش ۳ فقط **ترتیب داده‌ها** را تست می‌کنیم. مقدار برگشتی `SortStats` را در این مرحله نادیده می‌گیریم و شمارش مقایسه و جابه‌جایی را در بخش ۴ اضافه می‌کنیم.

برای ادامه، فقط بنویس **«ادامه»**.', '2026-12-20 06:20:32.403061+00', '2026-12-21 10:09:21.339285+00', '') ON CONFLICT DO NOTHING;


--
-- Data for Name: translations; Type: TABLE DATA; Schema: public; Owner: amir404
--

INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('b1654beb66baeb88aa1b5dacafba71fa0c0c81e19510d959534b8be75c819d69', '# زبان برنامه نویسی Rust', '2026-12-17 15:22:06.782866+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('9fe798177006e6b45865a0274f6542bf06d52ed62661eec81295b57c9a54d82e', '*نوشته شده توسط: Steve Klabnik ، Carol Nichols و Chris Krycho با مشارکت جامعه  Rust*', '2026-12-17 15:24:58.683126+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('db0a391ef0ff533d689209f24578cb0b7586822cf9af9256601b7a5b0fc456f1', 'با استفاده از این ابزارها و سایر ابزارهای موجود در اکوسیستم Rust، توسعه‌دهندگان می‌توانند هنگام نوشتن کدهای سطح سیستم، بهره‌وری بالایی داشته باشند.', '2026-12-18 08:56:55.611536+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('179876d39796faae8c197d0473caab824919c87efcd52f9f9b889e67fb190c87', 'این نسخه از متن فرض می‌کند که شما از Rust نسخهٔ 1.99.1 (منتشرشده در 2026-10-15) یا نسخه‌های جدیدتر استفاده می‌کنید. همچنین باید در فایل *Cargo.toml* همهٔ پروژه‌هایتان مقدار `edition = "2024"` را تنظیم کرده باشید. با این کار، پروژه‌ها از اصطلاحات یا الگوهای نگارشی (idioms) رایج ویرایش (edition) ۲۰۲۴ زبان Rust استفاده می‌کنند. برای دستورالعمل نصب یا به‌روزرسانی Rust، [بخش «نصب» فصل ۱][install]<!-- ignore --> را ببینید و برای اطلاعات دربارهٔ ویرایش‌ها، [پیوست E][appendix-e]<!-- ignore --> را مطالعه کنید.', '2026-12-17 18:48:01.256222+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('d160c8a8ce6edbc84d441907e5bfaf03e7753b002c65bd05a2a86ab15181203b', 'این متن در [نسخه‌ی کتاب چاپی و کتاب الکترونیکی از انتشارات No Starch Press][nsprust] در دسترس است.', '2026-12-17 19:17:30.336796+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('a5cef94d7828fe756141f3b6d70bec92ac9d92639655c527a488484aaf48894e', 'نسخه‌ی HTML (وب) این کتاب به‌صورت آنلاین در [https://doc.rust-lang.org/stable/book](https://doc.rust-lang.org/stable/book) در دسترس است. اگر Rust را با `rustup` نصب کرده باشید، می‌توانید کتاب را به‌صورت آفلاین هم داشته باشید. برای باز کردن آن، دستور `rustup doc --book` را اجرا کنید.', '2026-12-17 18:53:37.108139+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('998b76b6db7da8bb04a2df0f5e7e6f9f7e21f67c438732578dc7611e7e8dc002', 'به *زبان برنامه‌نویسی Rust* خوش آمدید؛ کتابی مقدماتی درباره‌ی Rust. زبان برنامه‌نویسی Rust به شما کمک می‌کند نرم‌افزارهایی سریع‌تر و قابل‌اعتمادتر بنویسید. 

در طراحی زبان‌های برنامه‌نویسی، ارگونومی سطح بالا و کنترل سطح پایین اغلب در تقابل با یکدیگرند؛ اما Rust این تعارض را به چالش می‌کشد. Rust با برقراری تعادل میان توانمندی فنی بالا و تجربه‌ی توسعه‌ی عالی، به شما این امکان را می‌دهد که جزئیات سطح پایین (مانند مصرف حافظه) را کنترل کنید، بدون آنکه با دردسرهایی که به‌طور سنتی با چنین کنترلی همراه است مواجه شوید.', '2026-12-18 08:41:43.73435+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('69f53908265db376ad1fbca38f90c6fc134cac24fd53b4a13b703d752322f1c1', 'Rust ثابت کرده است که ابزاری کارآمد برای همکاری در تیم‌های بزرگ توسعه‌دهندگان با سطوح متفاوتی از دانش برنامه‌نویسی سیستمی (systems programming) است. 

کدهای سطح پایین مستعد انواع باگ‌های ظریف و پنهان هستند؛ باگ‌هایی که در بیشتر زبان‌های دیگر، تنها با تست‌های گسترده و بازبینی دقیق کد توسط برنامه‌نویسان باتجربه شناسایی می‌شوند. 

در Rust، کامپایلر (compiler) نقش دروازه‌بان را ایفا می‌کند؛ به این ترتیب که از کامپایل کدهایی که حاوی چنین باگ‌های گریزپایی هستند — از جمله باگ‌های همروندی (concurrency) — خودداری می‌کند. 

با کار کردن در کنار کامپایلر، تیم می‌تواند به‌جای صرف وقت برای شکار باگ‌ها، تمرکز خود را بر منطق اصلی برنامه بگذارد.', '2026-12-18 08:50:35.914337+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('6828bdca26f7bb8d00a5c9be37ab71c4fc3ece0cc2380309482d42211dbbdae1', '* Cargo، ابزار داخلی مدیریت وابستگی‌ها و ساخت، افزودن، کامپایل و مدیریت وابستگی‌ها را در سراسر اکوسیستم Rust بی‌دردسر و یکپارچه می‌کند.
* ابزار قالب‌بندی `rustfmt` سبک کدنویسی یکدستی را در میان توسعه‌دهندگان تضمین می‌کند.
* ابزار Rust Language Server امکان یکپارچه‌سازی با محیط‌های یکپارچه‌ی توسعه (IDE) را برای تکمیل خودکار کد و نمایش پیام‌های خطای درون‌خطی فراهم می‌سازد.', '2026-12-18 08:55:13.461573+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('3caa93daa75fb5cc0925dcfc689e60d87bf1aba8b82c775e57e38ce9c769a034', 'چند [ترجمه‌ی][translations] دیگر که توسط جامعه‌ی کاربران تهیه شده‌اند نیز در دسترس هستند.', '2026-12-17 19:07:10.046756+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('ea3cec73fc9dcc9abec1920d696b1821db73441614a49250ad37884b01f41812', '> 
> **🚨 به دنبال تجربه‌ی یادگیری تعاملی‌تر هستید؟ نسخه‌ی متفاوتی از کتاب Rust را امتحان کنید؛ با امکاناتی شامل آزمون‌های کوتاه (quizzes)، هایلایت‌کردن متن، تصویرسازی‌ها و موارد دیگر**: <https://rust-book.cs.brown.edu>', '2026-12-17 19:40:52.27864+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('69a1be54a311272c47f0846ca762d997cfe0cb719a7164cdf6cf79ce372fdcf0', '# پیش‌گفتار', '2026-12-17 19:45:01.547513+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('1eaa2daf85efb2d16aec09e4dd45028abe194930c4103b17a83aaf695897c80f', '### دانشجویان', '2026-12-18 09:00:55.158748+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('7eaf255f2e636c07f2ec7ebb5bc6bdc60094482320440577710448dc267f4f01', '### شرکت ها', '2026-12-18 09:03:54.320753+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('2110f53200aa2840387e665383e611d7a2a91d3eb7213544a02370c5528253b5', '## این کتاب برای چه کسانی است', '2026-12-18 09:22:12.785907+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('4f1bd6221c5dc054f51e5c84ac9830b3ed003abe144f4ec9a2bdf9924b722495', '## چگونه از این کتاب استفاده کنیم', '2026-12-18 09:32:51.889067+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('05a420605954de875c31cb3ded53f8962b5819bb8e0e07f02e0a81e6429800bd', '* نصب Rust روی لینوکس، macOS و ویندوز
* نوشتن برنامه‌ای که `Hello, world!` چاپ می‌کند
* استفاده از `cargo`، مدیر بسته‌ (package manager) و سیستم ساختِ (build system) زبان Rust', '2026-12-18 20:22:02.695863+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('43c8e575daeda56403b76b6e6fb3d641ce42936abbec19f0215b608e520a0c67', '### به‌روزرسانی و حذف', '2026-12-20 08:42:56.12521+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('3f72414529f8f338574a665beb414ba41042871f6e911bbee9a26d2f131a2aff', '### مطالعه‌ی مستندات محلی', '2026-12-20 08:59:46.164053+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('f11c4d1f453ed3c6e32f68874882f00e91e55cd6260b0ddf113e267ca6fcfbe8', '|فریس|معنا|
|------|-------|
|<img src="img/ferris/does_not_compile.svg" class="ferris-explain" alt="فریس با یک علامت سؤال"/>|این کد کامپایل نمی‌شود!|
|<img src="img/ferris/panics.svg" class="ferris-explain" alt="فریس در حالی که دست‌هایش را بالا انداخته است"/>|این کد panic می‌کند!|
|<img src="img/ferris/not_desired_behavior.svg" class="ferris-explain" alt="فریس با یک چنگال بالا، در حال شانه بالا انداختن"/>|این کد رفتار مورد انتظار را تولید نمی‌کند.|', '2026-12-18 19:43:28.026949+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('52ce0d58eb0debb95f81456e9e7da3baecec69f73c821bd4ea850352d99f63b3', 'صدها شرکت بزرگ و کوچک از Rust در محیط عملیاتی برای کارهای گوناگونی استفاده می‌کنند؛ از جمله ابزارهای خط فرمان، وب‌سرویس‌ها، ابزارهای توسعه‌ی (tooling) DevOps، دستگاه‌های تعبیه‌شده، تحلیل و تبدیل فرمت صوت و تصویر، رمزارزها، بیوانفورماتیک، موتورهای جستجو، برنامه‌های کاربردی اینترنت اشیاء، یادگیری ماشین و حتی بخش‌های عمده‌ای از مرورگر وب فایرفاکس.', '2026-12-18 09:05:04.740317+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('90eb1cf9ba5c9b9cfe1e85ef695e86dc7ce8d2acef692d8c88feeec66b294f9b', 'Rust برای افرادی است که خواهان سرعت و پایداری در زبان برنامه نویسی هستند. منظور ما از سرعت، هم سرعت اجرای کدهای Rust است و هم سرعتی که Rust برای نوشتن برنامه‌ها در اختیارتان می‌گذارد.

بررسی‌های کامپایلر Rust پایداری برنامه را هنگام افزودن قابلیت‌های جدید و بازآرایی کد (refactoring) تضمین می‌کنند. این درست در تضاد با کدهای قدیمی و شکننده‌ای است که در زبان‌های فاقد این بررسی‌ها دیده می‌شود؛ کدهایی که توسعه‌دهندگان معمولاً از دست زدن به آن‌ها می ترسند. 

Rust با تلاش برای دستیابی به انتزاع‌های بدون هزینه (zero-cost abstractions) — ویژگی‌های سطح بالاتری که به کدهای سطح پایینی دقیقاً به همان سرعت کدهای دست‌نویس کامپایل می‌شوند — می‌کوشد کدهای امن، کدهایی سریع نیز باشند.', '2026-12-18 09:15:04.03513+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('5e348401ac576ffa46d9a975f5cdcdda8a0528605c05c8411c0a4468b087e766', 'بخش مهمی از فرآیند یادگیری Rust، یادگیری نحوه‌ی خواندن پیام‌های خطایی است که کامپایلر (compiler) نمایش می‌دهد؛ این پیام‌ها شما را به سمت کدی هدایت می‌کنند که به‌درستی کار کند. 

به همین دلیل، مثال‌های زیادی را آورده‌ایم که کامپایل نمی‌شوند و در کنار هر کدام، پیام خطایی را هم که کامپایلر در آن وضعیت نشان می‌دهد قرار داده‌ایم. 

پس بدانید که اگر مثالی به‌طور تصادفی وارد و اجرا کنید، ممکن است کامپایل نشود! حتماً متن اطراف مثال را بخوانید تا ببینید آیا کدی که قصد اجرای آن را دارید، از ابتدا قرار بوده خطا بدهد یا خیر. 

در بیشتر موقعیت‌ها، شما را به سمت نسخه‌ی درستِ هر کدی که کامپایل نمی‌شود هدایت خواهیم کرد. همچنین فریس (Ferris) به شما کمک می‌کند کدهایی که قرار نیست کار کنند، تشخیص دهید:', '2026-12-18 19:37:45.240234+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('a26ade8a1ed6d4fbf8009a47ad580398123c03f498397481dc6a9756282dd130', 'اگر همه‌ی این موارد درست است اما Rust همچنان کار نمی‌کند، جاهای مختلفی هست که می‌توانید از آن‌ها کمک بگیرید. در صفحه‌ی [جامعه‌ی کاربران][community] ببینید که چطور می‌توانید با سایر Rustaceanها (لقب بامزه‌ای که روی خودمان گذاشته‌ایم) ارتباط برقرار کنید.', '2026-12-20 08:38:58.092811+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('b5f33b1abb40168ac054a98fb4dd0ee208897111934d95993450e245fd8ab4e9', 'نکته: اگر به هر دلیلی ترجیح می‌دهید از `rustup` استفاده نکنید، لطفاً برای گزینه‌های بیشتر به صفحه‌ی [سایر روش‌های نصب Rust][otherinstall] مراجعه کنید.', '2026-12-19 09:05:41.560825+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('867f39bba52637e5a178cab0e1587fd494931ce7b6df2a4d2228b999ba0903a9', 'در بیشتر مواقع، شما را به سمت نسخه‌ی درستِ هر کدی که کامپایل نمی‌شود هدایت خواهیم کرد.', '2026-12-18 19:51:23.679707+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('3b47ba7fdc0acf9e9db17281ecfe6cc7b815acefe07422038d206a4e111b2bf4', '## کد منبع (Source Code)', '2026-12-18 19:52:54.179683+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('e4a9179372cab4c43e37d6f3581f8d49e049555255634c8aaab10833e0a46ba2', 'باید شماره‌ی نسخه، هش کامیت (commit hash) و تاریخ کامیتِ آخرین نسخه‌ی پایدار (stable version) منتشرشده را در قالب زیر ببینید:', '2026-12-20 08:31:11.43412+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('21ae01108a7095bad57b94594c948fa215d6156bf61b9a841b2e76bf70a63c8c', 'در PowerShell ویندوز:', '2026-12-20 08:35:48.606427+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('bada92f5545698d327177f3dcb89b70bb5d37d29af5b2b71c977357355669532', 'اگر این اطلاعات را می‌بینید، یعنی Rust را با موفقیت نصب کرده‌اید! 

اگر این اطلاعات را نمی‌بینید، به شکل زیر بررسی کنید که آیا Rust در متغیر سیستمی (system variable) `%PATH%` شما قرار دارد یا نه.', '2026-12-20 08:33:58.034193+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('4d02426ee53a0e946897daebd7213927a4bfbcfc7b1c1ef85464b0890d98457f', 'در لینوکس و macOS:', '2026-12-20 08:36:19.759665+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('d260d5954522bc9bbb9394de7f4497a452dbb358412cb13d1502b5da001df40d', 'وقتی Rust را از طریق `rustup` نصب کردید، به‌روزرسانی به نسخه‌ی تازه منتشرشده کار ساده‌ای است. در shell خود، اسکریپت به‌روزرسانی زیر را اجرا کنید:', '2026-12-20 08:44:23.482445+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('a2fda5323258db508ec8232557f65638feb0b5be4ee22d180fe242b4e8e82ca6', 'برای حذف Rust و `rustup`، اسکریپت حذف زیر را در shell خود اجرا کنید:', '2026-12-20 08:52:31.900894+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('99d06e158609f20233ec6e9c8ecf7ac656b40d1b10c4e4cc5df09c886de8fee9', '### استفاده از ویرایشگرهای متن و محیط‌های یکپارچه‌ی توسعه (IDEs)', '2026-12-20 09:09:25.193956+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('7386cd7e028d169d5a82dc645077ba9e94f10f85bd0cba703a4ac24d9680442c', 'دوم این‌که، رشته‌ی (string) `"Hello, world!"` را می‌بینید. ما این رشته را به‌عنوان آرگومان به `println!` ارسال می‌کنیم و رشته روی صفحه چاپ می‌شود.', '2026-12-21 07:29:12.456057+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('fe74b87b4ca3f1e4f4f8c367bdcab2d957c6c438c9ba63e857c647cbe9e94f8b', '### افرادی که برای سرعت و پایداری ارزش قائلند', '2026-12-18 09:09:40.472201+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('23b062007fce84b8f2928a427cca6f3b42bd400ab89251bc13026553fb421434', 'زبان Rust امیدوار است از کاربران بسیار دیگری نیز پشتیبانی کند؛ مواردی که در اینجا به آن‌ها اشاره شد صرفاً برخی از بزرگ‌ترین ذی‌نفعان آن هستند. 

در مجموع، بزرگ‌ترین هدف Rust این است که با فراهم ساختن امنیت *و* بهره‌وری، سرعت *و* ارگونومی، مصالحه هایی (trade-offs) که برنامه‌نویسان دهه‌ها پذیرفته بودند را از میان بردارد. 

Rust را امتحان کنید و ببینید آیا انتخاب‌هایش برای شما نیز کارساز است یا خیر.', '2026-12-18 09:19:36.833822+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('4fb0d3b86171fefb084800c14cd6ddf745f2f6f3f9da235623eedd14a9101702', 'Rust برای دانشجویان و همه‌ی کسانی است که به یادگیری مفاهیم سیستمی علاقه دارند. افراد زیادی با استفاده از Rust، مباحثی مانند توسعه‌ی سیستم‌های عامل را یاد گرفته‌اند. 

جامعه‌ی کاربران (community) بسیار پذیرا است و با کمال میل به پرسش‌های دانشجویان پاسخ می‌دهد. تیم‌های Rust با تلاش‌هایی مانند این کتاب، قصد دارند مفاهیم سیستمی را برای افراد بیشتری، به‌ویژه تازه‌واردها به دنیای برنامه‌نویسی، دسترس‌پذیرتر کنند.', '2026-12-18 09:02:38.836912+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('96fcf4c8397cf38f06d7106c5150fd98fc3df50fabf3160557120455b10aaf93', 'این کتاب فرض می‌کند که شما قبل از این به زبان برنامه‌نویسی دیگری کد نوشته‌اید، اما هیچ فرضی درباره‌ی اینکه آن زبان کدام است ، ندارد. 

ما تلاش کرده‌ایم مطالب کتاب برای افرادی با زمینه های برنامه‌نویسی متنوع، کاملاً قابل استفاده و دسترس‌پذیر باشد. 

ما زمان زیادی را صرف توضیح اینکه برنامه‌نویسی *چیست* یا چطور باید به آن فکر کرد ، نمی‌کنیم. اگر کاملاً در برنامه‌نویسی تازه‌کار هستید، مطالعه‌ی کتابی که به طور خاص به آموزش مقدماتی برنامه‌نویسی می‌پردازد ، برایتان مناسب‌تر خواهد بود.', '2026-12-18 09:25:22.031676+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('8f5adba02d8b21694175b7f902dbf39c7711f58a8459a07d5dad480b1c2fba9d', 'به‌طور کلی، این کتاب فرض می‌کند که شما آن را به‌ترتیب از ابتدا تا انتها می‌خوانید. 

فصل‌های بعدی بر پایه‌ی مفاهیم فصل‌های قبلی بنا شده‌اند، و ممکن است فصل‌های اولیه به جزئیات موضوع خاصی وارد نشوند، اما در فصل‌های بعدی دوباره به آن موضوع بازخواهند گشت.', '2026-12-18 09:35:52.690251+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('ed5025fc618ef807777860f12bb7ef015d81e315169f1e7e96c99669a6931910', 'در این کتاب با دو نوع فصل مواجه خواهید شد: فصل‌های مفهومی و فصل‌های پروژه‌محور. 

در فصل‌های مفهومی، با جنبه‌ای از Rust آشنا می‌شوید. در فصل‌های پروژه‌محور، برنامه‌های کوچکی را با هم می‌سازیم و آنچه را تا آنجا آموخته‌اید به کار می‌گیریم. 

فصل ۲، فصل ۱۲ و فصل ۲۱ پروژه‌محور هستند؛ بقیه‌ی فصل‌ها ، مفهومی‌اند.', '2026-12-18 09:40:27.72304+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('d1077b71f9cc08ef57ed9b77c810738bdd7576cedd90464ea5b518274da176fd', '**فصل ۱۰** به بررسی دقیق جنریک‌ها (generics)، traitها و طول عمرها (lifetimes) می‌پردازد؛ قابلیت‌هایی که به شما امکان می‌دهند کدهایی بنویسید که برای انواع داده‌ی گوناگون کاربرد دارند. 

**فصل ۱۱** درباره‌ی تست‌نویسی است؛ امری که حتی با وجود تضمین‌های امنیتی Rust، برای اطمینان از صحت منطق برنامه‌تان ضروری خواهد بود. 

**فصل ۱۲**، پیاده‌سازی اختصاصی خودمان را درباره زیرمجموعه‌ای از قابلیت‌های ابزار خط فرمان `grep` می‌سازیم که متنی را درون فایل‌ها جستجو می‌کند. برای این کار ، بسیاری از مفاهیمی که فصل‌های گذشته بررسی کردیم ، استفاده خواهیم برد.', '2026-12-18 17:01:13.382722+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('eae0218f7f5a7c15c91f29bba7c6495f18b2013c8ad891ffe7fb2641656eeb4a', 'بیایید سفرتان را در دنیای Rust آغاز کنیم! مطالب زیادی برای یادگیری وجود دارد، اما هر سفری از نقطه‌ای شروع می‌شود. در این فصل، به موارد زیر خواهیم پرداخت:', '2026-12-18 20:19:14.871791+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('a15d12503bf00f654df068bd9e5af6259db1703ac04a61365b991ce52557e5ea', '## نصب', '2026-12-18 20:24:58.968739+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('780835f37122a9e48bb947ca9151714ce9e862ab14bbcd5ddfab18d9aae15392', 'اولین قدم، نصب Rust است. ما Rust را از طریق `rustup` دانلود خواهیم کرد؛ ابزاری خط فرمان (command line tool) برای مدیریت نسخه‌های Rust و ابزارهای مرتبط. برای دانلود ، به اتصال اینترنت نیاز خواهید داشت.', '2026-12-19 09:06:47.379321+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('836f4a93cdda585af9f5aa0e9352341689c6b6dd6858d82b3e4c77475cd19347', '## Rust برای چه کسانی است', '2026-12-18 08:44:48.864228+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('0593459c6a60806deb25f353e2ec1b4c7d9f173dd50e00b66782460882bf528f', 'محبوبیت Rust را می‌توان به‌سادگی با اشاره به ویژگی‌های خوبِ آن توضیح داد. چه کسی امنیت حافظه (memory safety) و عملکرد سریع نمی‌خواهد؟ چه کسی کامپایلر (compiler) دوست‌داشتنی و یاری‌رسان نمی‌خواهد؟ و چه کسی ابزارهای توسعه‌ی عالی (tooling) نمی‌خواهد؟ اینها تنها بخشی از ده‌ها ویژگی ارزشمند دیگر است.

اما نه افراد و نه شرکت‌های بزرگ، زبانی را فقط بر اساس ویژگی‌های خوبش انتخاب نمی‌کنند. پذیرش زبان جدید به سرمایه‌گذاری زمان، تلاش و پول نیاز دارد، و این سرمایه‌گذاری قبل از آن است که بازدهی احتمالی از نظر سرعت یا امنیت به دست آید. کسانی که این زبان را به کار می‌گیرند باید مطمئن باشند Rustی که رویش سرمایه‌گذاری می‌کنند، پابرجاست و ماندگار خواهد بود.

اینکه Rust انتخابی مطمئن، سرمایه‌گذاری خوب و وقتی به‌جا صرف‌شده به شمار می‌آید، نشان‌دهنده‌ی کیفیت کلی آن است. همچنین نشان می‌دهد که چه میزان اعتماد به جامعه‌ی کاربران (community) پرشوری وجود دارد که این زبان را می‌سازد و نگه‌داری می‌کند.', '2026-12-18 07:58:57.020419+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('b6d8a883f08097632160e0d813dee2f7c115ceaeef90d02edeecbc5932910f23', 'این ویرایش (edition) از کتاب *The Rust Programming Language* به‌روزرسانی‌های جامع و اطلاعات تازه و مهمی ارائه می‌دهد. این کتاب سیر تکامل زبان را بازتاب می‌دهد و پیشرفت‌ها و تحولات جدیدِ فراوانی را در بر می‌گیرد. 

مهم‌تر از همه، این اثر نمایانگر حجم عظیمی از تفکر، تخصص، زمان و همکاری جمعی است؛ تلاشی که جامعه‌ی کاربرانِ عمیقاً متعهد برای هرچه بهتر کردن Rust صرف کرده‌اند. 

این کتاب برای همه ، مطالب مفیدی دربر دارد؛ چه توسعه‌دهنده‌ای باتجربه باشید که برای نخستین بار به سراغ Rust آمده است، و چه Rustacean باسابقه که به دنبال موضوعی خاص می‌گردد.', '2026-12-18 08:17:05.015795+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('3bed367991ebfb4b73f9de78e2eeebfc74aa6bb9da1a573cd1f929c143ff4dbb', 'به نظر من، آنچه Rust را واقعاً متمایز و منحصربه‌فرد می‌کند، توانایی آن در توانمندسازی شما، یعنی کاربر، برای رسیدن به اهدافتان است؛ چه به‌صورت فردی کار کنید و چه از طریق همکاری با دیگران. 

طراحی حساب‌شده و سنجیده، یکی از اصول بنیادین جامعه‌ی کاربران (community) زبان Rust است. این زبان به‌گونه‌ای ساخته شده که از شما پشتیبانی کند و این امکان را به شما بدهد که ایده‌هایتان را به واقعیت تبدیل کنید. 

جامعه‌ای متنوع و پرشور از برنامه‌نویسان Rust (موسوم به Rustaceans) اینجاست تا به شما خوش‌آمد بگوید. پروژه‌ی Rust برای نگه‌داری و توسعه‌ی این زبان شگفت‌انگیز شکل گرفته است و بنیاد Rust نیز تلاش می‌کند تا امنیت، پایداری و پشتیبانیِ مناسب از اکوسیستم Rust را تضمین کند.', '2026-12-18 08:09:48.587092+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('5669680065b9ef886e5af324597400c68e19210ba4f9ad87aa515d0e39a9c5f7', 'کتاب *The Rust Programming Language* اثری ارزشمند و محبوب در جامعه‌ی کاربران Rust است، و اطمینان دارم این ویرایش، معلمی سودمند و راهنمایی دلگرم‌کننده در مسیر یادگیری Rust برای شما خواهد بود. 

با یادگیری Rust، به هزاران نفر در سراسر جهان می‌پیوندید که در ساخت نرم‌افزارهای بهتر، امن‌تر و لذت‌بخش‌تر سهیم هستند. امیدوارم این کتاب الهام‌بخش شما در خلق آثاری بزرگ باشد.', '2026-12-18 08:20:49.704771+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('a1f1b4cbafa7b7f050895517743942889575b16f1b6d865f3750f870231b2617', 'به جامعه‌ی کاربران Rust خوش آمدید!', '2026-12-18 08:22:29.71218+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('b6feaa48c51cdde27120602ce8fd88b180ac11e9ec5905a510c714bca6edb398', '* Bec Rumbul، مدیر اجرایی بنیاد Rust', '2026-12-18 08:24:38.395857+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('1cfabb9fbf64272210f460dda2e83849fc87153cd78f2a983507fc8c332e19fd', '# معرفی', '2026-12-18 08:31:57.337293+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('dca9264d01b65cb34fc36c6b2f987f1067f64b89f5f4c5890238c5b69684069a', 'نکته: این ویرایش (edition) از کتاب، همان [زبان برنامه‌نویسی Rust][nsprust] است که در نسخه چاپی و کتاب الکترونیکی از [No Starch Press][nsp] در دسترس است.', '2026-12-18 08:38:52.302881+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('bb743fc2b5ef9415730dce587010e4be40377d61fbe7212e1c96ad0cd0cf3a8d', 'Rust به دلایل مختلفی برای افراد زیادی گزینه‌ای ایده‌آل است. بیایید نگاهی به چند مورد از مهم‌ترین این گروه‌ها بیندازیم.', '2026-12-18 08:47:37.659223+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('66f78f6fc37f53df8a6a6d0bcde884e9a338e63bc44fb6ca20816d6d22e9b8b8', '### تیم‌های توسعه‌دهنده', '2026-12-18 08:48:28.842369+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('c7814c7efdccbb1e6a51e348271944b4e9eeec639253f0faa5559be6f2134532', 'Rust همچنین ابزارهای توسعه‌ی مدرن را به دنیای برنامه‌نویسی سیستمی می‌آورد:', '2026-12-18 08:52:19.476451+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('6d965d051341693f94792e0f5de744bbb73e1fab64646926f9ecc89348a231e0', '### توسعه دهندگان متن باز', '2026-12-18 09:07:27.122429+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('e535239f4bd1f5845b9679ba3261197d188027d65b316ca782533a15622cd787', 'Rust برای افرادی است که می‌خواهند زبان برنامه‌نویسی Rust، جامعه‌ی کاربران، ابزارهای توسعه و کتابخانه‌های آن را بسازند. بسیار خوشحال می‌شویم که شما هم در زبان Rust مشارکت داشته باشید.', '2026-12-18 09:08:11.802539+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('1c1cd563de5b574aa7bbb970723df7152ba6999f9bb7fd080d98b60a82ee9ede', '**فصل ۱** نحوه‌ی نصب Rust، چگونگی نوشتن برنامه‌ی «Hello, world!» و استفاده از Cargo — مدیر بسته (package manager) و ابزار ساخت Rust — را توضیح می‌دهد. 

**فصل ۲** مقدمه‌ای عملی برای نوشتن برنامه در Rust است که در طول آن با ساختن «بازی حدس عدد» پیش می‌روید. در این فصل، مفاهیم را در سطحی کلی بررسی می‌کنیم و در فصل‌های بعدی جزئیات بیشتری ارائه خواهد شد. 

اگر می‌خواهید بدون معطلی دست‌به‌کد شوید، فصل ۲ جای مناسبی برای این کار است. اما اگر یادگیرنده‌ای بسیار دقیق هستید و ترجیح می‌دهید قبل از رفتن به مبحث بعدی تمام جزئیات را بدانید، شاید بهتر باشد از فصل ۲ بگذرید و مستقیم به سراغ **فصل ۳** بروید؛ فصلی که ویژگی‌هایی از Rust را پوشش می‌دهد که مشابه سایر زبان‌های برنامه‌نویسی هستند. سپس، هروقت خواستید آموخته‌های خود را در قالب پروژه پیاده کنید، می‌توانید به فصل ۲ برگردید.', '2026-12-18 09:47:04.986903+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('7f1150a005d291bef2d547bdad87f5a0f294dbced4fa3239c9c69aae53d4684a', '**فصل ۱۸** به این موضوع می‌پردازد که الگوهای نگارشی (idioms) در Rust چگونه با اصول برنامه‌نویسی شیءگرا (object-oriented programming) مقایسه می‌شوند؛ اصولی که شاید از قبل با آن‌ها آشنا باشید. 

**فصل ۱۹** مرجعی است برای الگوها و تطبیق الگو (pattern matching)؛ شیوه‌هایی قدرتمند برای بیان ایده‌ها در سرتاسر برنامه‌های Rust. 

**فصل ۲۰** شامل مجموعه‌ای متنوع و جذاب از مباحث پیشرفته است، از جمله Rust ناامن (unsafe Rust)، ماکروها (macros)، و نکات بیشتری درباره‌ی طول عمرها (lifetimes)، traitها، نوع‌ها، توابع و closureها.', '2026-12-18 17:25:04.157214+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('1ad605d198d70c054d14f808f6b6216edf9137c8debe965add02ad62a5ee3d3e', '**فصل ۴** با سیستم مالکیت (ownership) در Rust آشنا می‌شوید. 

**فصل ۵** به structها و متدها می‌پردازد. 

**فصل ۶** شامل enumها، عبارت‌های `match` و ساختارهای کنترل جریان `if let` و `let...else` است.

شما از structها و enumها برای ساخت انواع سفارشی استفاده خواهید کرد.', '2026-12-18 09:53:33.998537+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('9a7471ddf603ad029c3f42433afe6534c6c2cdc8ef102cd7653c67012ae2bb5b', '**فصل ۷**، با سیستم ماژول (module) در Rust و قوانین دسترسی (privacy rules) برای سازمان‌دهی کد و API عمومی آن آشنا می‌شوید. 

**فصل ۸** به بررسی برخی از ساختارهای داده‌ی مجموعه‌ای (collection data structures) پرکاربرد در کتابخانه‌ی استاندارد می‌پردازد: وکتورها (vectors)، رشته‌ها (strings) و هش‌مپ‌ها (hash maps). 

**فصل ۹** ، فلسفه و تکنیک‌های مدیریت خطا (error handling) در Rust را بررسی می‌کند.', '2026-12-18 10:57:03.560044+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('8e746ea494a29c5dc6df972783b70e28afc8ccc857fe6a7dbda4e5069affd5db', '**فصل ۱۳** به بررسی closureها و iteratorها می‌پردازد؛ قابلیت‌هایی در Rust که از زبان‌های برنامه‌نویسی تابعی (functional programming) سرچشمه می‌گیرند. 

در **فصل ۱۴**، نگاهی عمیق‌تر به Cargo می‌اندازیم و درباره‌ی بهترین شیوه‌ها (best practices) برای به‌اشتراک‌گذاری کتابخانه‌هایتان با دیگران صحبت خواهیم کرد. 

**فصل ۱۵** به اشاره‌گرهای هوشمند (smart pointers) اختصاص دارد که کتابخانه‌ی استاندارد (standard library) در اختیارتان می‌گذارد، و همچنین traitهایی که عملکرد آن‌ها را ممکن می‌سازند.', '2026-12-18 17:14:23.729343+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('833842a86bbc66ea971b519e8b478ac0c485be59a7b987f1c4a94d03400e19d6', '**فصل ۱۶**، مدل‌های مختلف برنامه‌نویسی همروند (concurrent programming) را بررسی می‌کنیم و درباره‌ی این صحبت خواهیم کرد که Rust چگونه کمکتان می‌کند تا بدون ترس در چندین thread برنامه‌نویسی کنید. 

**فصل ۱۷**، با تکیه بر همین مباحث جلوتر می‌رویم و ساختار دستوری async و await در Rust را همراه با taskها، futureها و streamها بررسی می‌کنیم؛ همچنین با مدل همروندی سبک‌وزنی که این ابزارها ممکن می‌سازند، آشنا خواهیم شد.', '2026-12-18 17:20:42.133372+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('e6444198fc73735005c6b486edc8a403959beb1c32e9f41dffeab6f4350d2f31', '**فصل ۲۱**، پروژه‌ای را کامل خواهیم کرد که وب‌سرور چند-threadی سطح پایین (low-level) را پیاده‌سازی می‌کنیم!', '2026-12-18 19:04:59.158876+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('18525b5ad73a058e0e4e8f733cabbe38a3b306cfdd83553642c65abb50dc387c', 'در پایان، چند پیوست (appendix) اطلاعات مفیدی درباره‌ی زبان در قالبی مرجع‌گونه ارائه می‌دهند. 

**پیوست A** کلمات کلیدی (keywords) زبان Rust را بررسی می‌کند؛ **پیوست B** به عملگرها (operators) و نمادهای Rust می‌پردازد؛ **پیوست C** شامل traitهای قابل اشتقاقِ (derivable) ارائه‌شده در کتابخانه‌ی استاندارد (standard library) است؛ **پیوست D** برخی از ابزارهای توسعه‌ی مفید را معرفی می‌کند و **پیوست E** ویرایش‌های (editions) زبان Rust را توضیح می‌دهد. در **پیوست F** می‌توانید ترجمه‌های این کتاب را پیدا کنید و در **پیوست G** نیز بررسی خواهیم کرد که Rust چگونه ساخته می‌شود و nightly Rust چیست.', '2026-12-18 19:24:10.065517+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('c80f0068ee84df02efdb5da02989692e1c1dbd9f4cda922ea5292c530e5870f0', 'هیچ روش اشتباهی برای خواندن این کتاب وجود ندارد: اگر می‌خواهید بخش‌هایی را رد کنید و جلوتر بروید، حتماً این کار را بکنید! 

البته ممکن است در صورت سردرگمی، لازم باشد به فصل‌های قبلی برگردید؛ اما در نهایت، هر روشی که برای شما بهتر جواب می‌دهد را در پیش بگیرید.', '2026-12-18 19:33:07.78116+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('9fb7c07811a460e5eb56130c33dd1659c3f5f82ccc8c0cf501a2320508af5d47', 'فایل‌های منبعی که این کتاب از روی آن‌ها تولید می‌شود را می‌توانید در [گیت‌هاب][book] پیدا کنید.', '2026-12-18 20:07:40.021429+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('71c5412ad127ba5fc601f7f626397f21687cee210cc38ca43f019cf860eaa34f', '# شروع به کار', '2026-12-18 20:18:19.833452+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('eba530e8e0cad6d84c18aa3b0860fb44a29a068ef6b712f0768786cd6fab3501', 'وقتی کمی به گذشته نگاه می‌کنیم، واقعاً شگفت‌انگیز است که زبان برنامه‌نویسی Rust از اولین انتشار پایدارش در سال ۲۰۱۵ تا امروز چه راه درازی پیموده است. در آن زمان، Rust توسط **جامعه‌ی کاربران (community)** کوچکی از علاقه‌مندان پرورش می‌یافت، درون Mozilla رشد می‌کرد و آهسته اما پیوسته توجه‌ها را به خود جلب می‌کرد. امروز، کمی بیش از یک دهه بعد، Rust یکی از محبوب‌ترین و پرتقاضاترین زبان‌های برنامه‌نویسی جهان است.

زبانی که روزگاری محدود به حوزه‌ای خاص بود، اینگونه بتواند جای پای محکمی در **برنامه‌نویسی سیستمی (systems programming)** پیدا کند ، دور از انتظار نبود ؛ اما گسترش سریع و استقبال جهانی از Rust برای بسیاری از ما غافلگیرکننده بود.

Rust بیش از پیش در جاهایی ظاهر می‌شود که هیچ‌کس انتظارش را نداشت ؛ و پشت هر یک از این کاربردها، جامعه‌ی کاربرانی از نوآوران حضور دارند که دست‌به‌دست هم داده‌اند تا به کمک Rust همه‌چیز را بهتر کنند.', '2026-12-18 21:13:10.91429+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('4aa97b336561bdbe5dda8ab8505ddf28bad861e22470ba4de5f5072869139a7e', '### نمادگذاری خط فرمان (Command Line Notation)', '2026-12-19 18:33:22.264577+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('33836441fe887d41f666180ac7d76c31c23043c1c488a13b9b8c1dbed6f7afcb', 'مراحل زیر ، آخرین نسخه‌ی پایدار **کامپایلر (compiler)** زبان Rust را نصب می‌کنند. Rust برای حفظ پایداری، تضمین می‌کند که همه‌ی مثال‌های این کتاب که کامپایل می‌شوند، با نسخه‌های جدیدتر Rust هم کامپایل شوند. 

ممکن است خروجی‌ها میان نسخه‌ها کمی تفاوت داشته باشند، چون Rust اغلب پیام‌های خطا و هشدارها را بهتر می‌کند. به عبارت دیگر، هر نسخه‌ی جدیدتر و پایدار Rust که با این مراحل نصب کنید، باید با محتوای این کتاب مطابق انتظار کار کند.', '2026-12-19 18:31:10.127203+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('61b3dce85b86776ab70b32f2c3eaa96f9afcde77288fa824164be79cfa557755', '### نصب `rustup` روی لینوکس یا macOS', '2026-12-19 18:39:03.616456+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('24187ddf5e6e2877f14f3948a187375a5b4a13b990bd57e2d421dfd80a1eb34b', 'اگر از لینوکس یا macOS استفاده می‌کنید، ترمینالی باز کنید و دستور زیر را وارد کنید:', '2026-12-19 18:40:05.687427+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('03b4ead67772df043d7440d31192a96087f395039bb88f1d2e09ded6bc5bf0b9', 'شما به *پیونددهنده* (linker) هم نیاز خواهید داشت؛ برنامه‌ای که Rust از آن استفاده می‌کند تا خروجی‌های کامپایل‌شده‌اش را درون فایلی به هم پیوند دهد. 

احتمالاً از قبل یکی دارید. اگر با خطاهای پیونددهنده روبه‌رو شدید، باید کامپایلر C نصب کنید که معمولاً پیونددهنده ای هم همراه خود دارد. کامپایلر C از این جهت هم مفید است که برخی پکیج های رایج Rust به کد C وابسته‌اند و به کامپایلر C نیاز خواهند داشت.', '2026-12-19 20:01:22.136102+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('d572e79ad23cf851238dc3fc2f92246b71745c33b0fa46bd77340535fd81aea3', 'دستور بالا اسکریپتی دانلود می‌کند و نصب ابزار `rustup` را آغاز می‌کند. 

ابزار `rustup` آخرین نسخه‌ی پایدار Rust را نصب می‌کند. ممکن است از شما رمز عبورتان خواسته شود. 

اگر نصب با موفقیت انجام شود، این سطر نمایش داده می‌شود:', '2026-12-19 18:42:31.432418+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('949572b6d661d607db58956a06cd2e565379cfacd185f928c734c8084a7c6d14', 'در macOS می‌توانید با اجرای دستور زیر ، کامپایلر C به دست آورید:', '2026-12-19 19:54:25.053809+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('cf842ea1c85808a542519b636ead50a7140cdaab9fb038fdd1bd1f3a876e3c3c', '### نصب `rustup` روی ویندوز', '2026-12-19 20:03:34.373274+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('eaa00ddf8e2dbf2badbdaab33c2bc70d635f5b25abb046ce64b3b77a0d3f8991', 'کاربران لینوکس معمولاً باید بر اساس مستندات توزیع خود، GCC یا Clang را نصب کنند. برای مثال، اگر از Ubuntu استفاده می‌کنید، می‌توانید بسته‌ی `build-essential` را نصب کنید.', '2026-12-19 20:00:20.477097+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('1cfa4cae28631e08a310a5e6b807715157fb9127b48f4d15fce3bf951c7a6a45', 'در ویندوز، به [https://www.rust-lang.org/tools/install][install]<!-- ignore
--> بروید و دستورالعمل‌های نصب Rust را دنبال کنید. در مرحله‌ای از فرایند نصب، از شما خواسته می‌شود Visual Studio را نصب کنید. این کار، پیونددهنده (linker) و کتابخانه‌های بومی موردنیاز برای کامپایل برنامه‌ها را فراهم می‌کند. اگر برای این مرحله به راهنمایی بیشتری نیاز دارید، به [https://rust-lang.github.io/rustup/installation/windows-msvc.html][msvc]<!--
ignore --> مراجعه کنید.', '2026-12-20 08:22:22.211499+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('faf385b0b6596453192d701cdd5073b8c1bc8bf3855bb2c10d560280c4efa14d', 'در ادامه‌ی این کتاب از دستورهایی استفاده می‌کنیم که هم در *cmd.exe* و هم در PowerShell کار می‌کنند. اگر تفاوت خاصی وجود داشته باشد، توضیح خواهیم داد که از کدام‌یک استفاده کنید.', '2026-12-20 08:24:06.769474+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('c6b72ab43705d5ab770a5434716bacabc7df0e102449f7a7dcddecbe28b1d923', '### عیب‌یابی', '2026-12-20 08:25:48.402417+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('4935770e4e362c0b7d77ff182ed31cb1f09b5e9d3c1337481bed58c230672bbe', 'برای بررسی اینکه آیا Rust به‌درستی نصب شده است یا نه، shell خودتان را باز کنید و این خط را وارد کنید:', '2026-12-20 08:28:24.232233+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('76824dbb338662ab38a6e187721bdad883d291e21348746b64d77a83463fcfe7', 'در CMD ویندوز:', '2026-12-20 08:35:08.071545+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('4287a6cbcec405c89beaff30eeee91467036c8abf420541bae27a4da902845a7', 'نصب Rust شامل نسخه‌ ای محلی از مستندات (documentation) نیز می‌شود تا بتوانید آن‌ها را به‌صورت آفلاین مطالعه کنید. 

برای باز کردن مستندات محلی در مرورگرتان، دستور `rustup doc` را اجرا کنید.', '2026-12-20 09:01:55.497982+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('e44853e3c989d7ca757b78364b8c947713388778a647d41521f120aa1b55082d', 'هر زمان که نوع (type) یا تابعی (function) در کتابخانه‌ی استاندارد (standard library) ارائه شده باشد و مطمئن نباشید چه کاری انجام می‌دهد یا چطور باید از آن استفاده کنید، برای پی بردن به آن از مستندات API استفاده کنید!', '2026-12-20 09:05:56.264933+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('2a0ad7b475706710d4405d650886784063d0af9639258c259aa352276da3fd61', 'در چندین مثال، از بسته‌های (packages) زبان Rust فراتر از کتابخانه‌ی استاندارد استفاده خواهیم کرد. برای کار با این مثال‌ها، یا باید به اینترنت متصل باشید یا این‌که این وابستگی‌ها (dependencies) را از قبل دانلود کرده باشید. 

برای دانلود پیشاپیشِ این وابستگی‌ها، می‌توانید دستورهای زیر را اجرا کنید. (بعداً با جزئیات توضیح خواهیم داد که `cargo` چیست و هر یک از این دستورها چه کاری انجام می‌دهند)', '2026-12-20 09:26:24.448782+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('f279af220f495a52ce029e311557b0bac22b7e8a9e1be3a3ec720dd9a9ffbbc0', 'این کتاب ، هیچگونه پیش‌فرضی درباره‌ی ابزارهایی که برای نوشتن کدهای Rust به کار می‌برید ندارد. تقریباً با هر ویرایشگر متنی کارتان راه می‌افتد! 

با این حال، بسیاری از ویرایشگرهای متن و محیط‌های یکپارچه‌ی توسعه (IDEها) پشتیبانی توکار (built-in) از Rust دارند. 

شما همیشه می‌توانید فهرستی نسبتاً به‌روز از انواع ویرایشگرها و IDEها را در [صفحه‌ی ابزارهای][tools] وب‌سایت Rust پیدا کنید.', '2026-12-20 09:13:54.178505+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('51fd7de8b64eb6e7a09fdf19ed646e6c68356a76d3ed78e8398371409c3d90a2', '### کار با این کتاب به‌صورت آفلاین', '2026-12-20 09:22:22.499278+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('642ec564ac1881fb4b0ee277f6d29612c773983e575f941e1e48c5466669ef0c', 'با این کار، فایل‌های دانلودشده‌ی این بسته‌ها در حافظه موقت (cache) ذخیره می‌شوند تا بعداً نیازی به دانلود دوباره‌ی آن‌ها نداشته باشید. 

پس از اجرای این دستور، دیگر نیازی به نگه‌داشتن پوشه‌ی `get-dependencies` ندارید. 

اگر این دستور را اجرا کرده‌اید، می‌توانید در ادامه‌ی کتاب از فلگِ (flag) آفلاین `--offline` در همه دستورهای `cargo` استفاده کنید تا به‌جای تلاش برای اتصال به شبکه، از همین نسخه‌های ذخیره شده در حافظه موقت ، استفاده شود.', '2026-12-20 09:39:59.803508+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('ade27b2967a5a670de9d525de146c131ba862d7cb0e386c27f9aa17a01e38abd', '## سلام ، دنیا!', '2026-12-20 09:51:44.877461+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('fb3ecb8b1bc878da00c199f053ae106314ba70b6c20e78ba0fdea76dc698e561', 'در این فصل و سراسر کتاب، برخی دستوراتی را نشان می‌دهیم که در **ترمینال (terminal)** اجرا می‌شوند. سطرهایی که باید در ترمینال وارد کنید، همه با `$` شروع می‌شوند. 

لازم نیست کاراکتر `$` را تایپ کنید. این علامت **نشانگر خط فرمان (command line prompt)** است و نشان می‌دهد هر دستور از کجا شروع می‌شود. 

سطرهایی که با `$` شروع نمی‌شوند، معمولاً خروجی دستور قبلی هستند. علاوه بر این، مثال‌های مخصوص PowerShell به‌جای `$` از `>` استفاده می‌کنند.', '2026-12-20 09:44:33.522697+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('2ca59d9738f28b14c05063fbd3e730755398048be6b9f03b11f1c4aa6acf014d', 'نکته: اگر می‌خواهید در پروژه‌های Rust به استایلی استاندارد پایبند بمانید، می‌توانید از ابزار اصلاح فرمت کد (formatter) خودکاری به نام `rustfmt` استفاده کنید تا کدتان را با استایل خاصی فرمت دهد (درباره‌ی `rustfmt` در [پیوست D][devtools]<!-- ignore --> بیشتر بخوانید). 

تیم Rust این ابزار را همراه توزیع استاندارد Rust قرار داده است، همان‌طور که `rustc` را قرار داده، پس باید از قبل روی کامپیوتر شما نصب شده باشد!', '2026-12-21 05:42:55.379063+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('510d7e79a3dd56a35bf7d587b1c258f20145e2bbf55e173ad56e0a064f64589b', 'اول از همه، `println!` ماکرو ای (macro) در Rust فراخوانی می‌کند. اگر به‌جای ماکرو تابعی فراخوانی می‌شد، به‌صورت `println` (بدون `!`) نوشته می‌شد. 

ماکروهای Rust راهکاری برای نوشتن کدهایی هستند که جهت گسترش ساختار دستوری (syntax) Rust، کد تولید می‌کنند. ما در [فصل ۲۰][ch20-macros]<!-- ignore --> با جزئیات بیشتری به آن‌ها خواهیم پرداخت. در حال حاضر، فقط کافی است بدانید که استفاده از `!` یعنی به‌جای تابع معمولی، ماکرو را فراخوانی می‌کنید و این‌که ماکروها همیشه از همان قواعد توابع پیروی نمی‌کنند.', '2026-12-21 07:26:35.479194+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('7b5a93a04bba0d27f236f2a67403ea240401e0fcbedd92d683c6d4a53809f3f9', 'سوم این‌که این خط را با سمیکالن (semicolon) (`;`) به پایان می‌رسانیم که نشان می‌دهد این عبارت (expression) تمام شده و عبارت بعدی آماده‌ی شروع است. 

اغلب خطوط Rust با سمیکالن تمام می‌شوند.', '2026-12-21 07:32:43.720142+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('494cafe385e3ba100efbb0bcad25234ea3c185cb4e1d893a020079f220a161b5', 'شما به‌تازگی برنامه‌ای که ساخته بودید را اجرا کردید؛ پس بیایید هر مرحله از این فرایند را بررسی کنیم.', '2026-12-21 20:02:28.77144+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('69ea44fcbf1be78e1bfff53370ae7bb227f0b52de7da758ab3e1f64f3d10da24', 'قبل از اجرای برنامه‌ی Rust، باید آن را با استفاده از کامپایلر (compiler) زبان Rust کامپایل کنید. برای این کار، دستور `rustc` را وارد می‌کنید و نام فایل منبع (source file) خود را مانند زیر به آن می‌دهید:', '2026-12-21 20:03:39.134126+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('d80b2aa065f8bb8dee6e175d3ca3a638cb5035315837be951368c09cb7f36b71', 'اگر با C یا ++C کار کرده باشید، متوجه خواهید شد که این دستور شبیه `gcc` یا `clang` است. 

پس از کامپایل موفق، Rust فایل اجرایی باینری (binary executable) خروجی می‌دهد.', '2026-12-21 20:05:51.170814+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('9b6c2aa57e062697ec8428bba9042d0c8275b9a16f274640cc754d7b18053f6e', 'کار را با ساختن دایرکتوری (پوشه یا فولدر) جدید برای ذخیره‌ی کدهای Rust خود شروع می‌کنید. 

برای Rust فرقی نمی‌کند کدهایتان کجا قرار داشته باشند، اما برای تمرین‌ها و پروژه‌های این کتاب پیشنهاد می‌کنیم دایرکتوریِ *projects* را درون دایرکتوری خانگی (home directory) خود بسازید و همه‌ی پروژه‌هایتان را در آن نگه دارید.', '2026-12-20 10:14:31.079076+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('95f5c3199506fe7b5a584690e64a386b3eae5dfe983f66b84f57b2571c6c7f51', 'نکته: این کتاب فرض می‌کند که آشنایی اولیه‌ای با خط فرمان (command line) دارید.

Rust هیچ اجبار خاصی درباره‌ی نحوه ویرایش، ابزارهای توسعه (tooling) یا محل قرارگیری کدهایتان ندارد؛ بنابراین اگر ترجیح می‌دهید به‌جای خط فرمان از IDE استفاده کنید، با خیال راحت IDE محبوبتان را به کار ببرید. 

امروزه بسیاری از IDEها تا حدی از Rust پشتیبانی می‌کنند؛ برای جزئیات بیشتر، مستندات همان IDE را بررسی کنید. تیم Rust تمرکز خود را بر ارائه‌ی پشتیبانی عالی در IDEها از طریق `rust-analyzer` گذاشته است. برای جزئیات بیشتر، [پیوست D][devtools]<!-- ignore --> را ببینید.', '2026-12-20 10:02:05.984395+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('22e946037fb6802c462c284f53c0238ac7c8afd3575e527e2cac193c4a1226b9', '### آماده‌سازی دایرکتوری پروژه', '2026-12-20 10:08:11.847258+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('f199769443c921af25cd3c7ad19a7258e7c98f46ede78f4e5e4a77c91049dba7', 'ترمینالی (terminal) باز کنید و دستورهای زیر را وارد کنید تا دایرکتوریِ *projects* ، و سپس درون دایرکتوری *projects*، دایرکتوری مخصوص پروژه‌ی «Hello, world!» را بسازید.', '2026-12-20 10:18:20.270606+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('9177877afee1a3106b0dd6843541f808678413a3a09e942ec8a13c877db1e3f1', 'main.rs', '2026-12-20 13:35:36.845737+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('c5335694273a3163f5ae7a2c85e95f65dc0c2b0f31e03e29a5e867c8d46a18c4', 'برای لینوکس، macOS و PowerShell در ویندوز، این دستور را وارد کنید:', '2026-12-20 13:01:23.189382+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('172091f75db4456325e83d7401897118f332b4b1c2257c8522098e76227da9fc', 'برای CMD در ویندوز، این دستور را وارد کنید:', '2026-12-20 13:03:11.067553+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('12d56b91fddcfa140f8a4c7f6247df4d2fe03190775693cdb4e7f5e61ee34052', '### مبانی برنامه‌های Rust', '2026-12-20 13:04:47.86981+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('3bdf5eadd8fc6e036cf5a6597042dfd75f4fd1c76af89e4e3c3782778dcbefb0', 'سپس فایل منبع جدیدی بسازید و نام آن را *main.rs* بگذارید. 

فایل‌های Rust همیشه با پسوند *rs.* تمام می‌شوند. اگر نام فایل شما بیشتر از یک کلمه دارد، طبق قرارداد مرسوم، آن‌ها را با آندرلاین (underscore) از هم جدا کنید؛ مثلاً به‌جای *helloworld.rs* از *hello_world.rs* استفاده کنید.', '2026-12-20 13:07:45.664908+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('9023f7aa47efeecb07f0e044433ee499aa6beb3f765071c86af954fd8a695a5e', 'بیایید این برنامه‌ی «Hello, world!» را با جزئیات بررسی کنیم. 

این اولین تکه از پازل است:', '2026-12-21 05:23:46.039203+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('9eaba25c32fc7c3008d052726bc2120f56be9fd6645fbc497ebeca9f000135a6', 'حالا فایل *main.rs* را که تازه ساخته اید ، باز کنید و کد فهرست ۱-۱ را در آن وارد کنید.', '2026-12-20 13:35:09.791884+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('3c730f7d032c708a946a564d574cdac9b8cb44fa3e9b4508fce37b4d57d97ef9', 'فهرست ۱-۱: برنامه‌ای که `Hello, world!` چاپ می‌کند', '2026-12-20 13:44:40.948694+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('41ac2874251e54680f1800dfb38d11b0e1676f1ff87bd0a69f544fc1c9a542f4', 'در ویندوز ، به‌جای `./main`، دستور `.\main` وارد کنید:', '2026-12-20 14:05:06.591393+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('7180a0059cd90a0204a946ffed2a85e7228bf066508feb63822adf6ccac1cdbb', 'اگر `Hello, world!` چاپ شد، تبریک می‌گویم! شما به‌طور رسمی برنامه‌ی Rust نوشته‌اید. این شما را به برنامه‌نویس Rust تبدیل می‌کند — خوش آمدید!', '2026-12-20 15:08:36.736471+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('95b5d6e63d13d71d3d913af11ef4cddc8786f189cf21f5238c10c0786d73d236', 'فایل را ذخیره کنید و در دایرکتوری *projects/hello_world/~* به پنجره‌ی ترمینال خود برگردید. 

در لینوکس یا macOS، دستورهای زیر را برای کامپایل و اجرای فایل وارد کنید:', '2026-12-20 13:47:28.044517+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('b941cf815b5475416708db4a1da5e274084722ea2c4003060610212e116be86e', 'مستقل از سیستم‌عاملتان، رشته‌ی `Hello, world!` باید در ترمینال چاپ شود. 

اگر این خروجی را نمی‌بینید، به قسمت [«عیب‌یابی»][troubleshooting]<!-- ignore --> در بخش نصب مراجعه کنید تا راه‌های دریافت کمک را ببینید.', '2026-12-20 14:06:33.866418+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('40d51329e622dbda2e3012342b9ac07db473c9dc04b4302765894aecb63a7bc8', '### کالبدشکافی برنامه‌ی Rust', '2026-12-21 05:22:43.908027+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('8630b43e130ab18083a0c817eee6eddb4ec6fee48a64dd7335a941fb23eacadc', 'این خطوط تابعی به نام `main` تعریف می‌کنند. 

تابع `main` ویژه است: همیشه اولین کدی است که در هر برنامه‌ی باینری Rust (executable) ، اجرا می‌شود.

اینجا، خط اول تابعی به نام `main` تعریف می‌کند که هیچ پارامتری ندارد و چیزی برنمی‌گرداند. اگر پارامتری وجود داشت، داخل پرانتزها (`()`) قرار می‌گرفت.', '2026-12-21 05:30:55.122475+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('28fca9c43a6dd33c1b8983f721609005203e17556311bffc3152473316e1d83b', 'بدنه‌ی تابع درون `{}` قرار می‌گیرد. Rust برای همه‌ی بدنه‌های تابع ، آکولاد را اجباری می‌داند. 

این روش ، استایل کدنویسی خوبی است که آکولاد باز را در همان خط تعریف تابع قرار دهید و فاصله ای بین آن‌ها بگذارید.', '2026-12-21 05:35:15.511617+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('3f79f13b472cfe6c2d0f8500108bea548604140f992802d3fff2d2258b3e3bac', 'بدنه‌ی تابع `main` شامل کد زیر است:', '2026-12-21 05:46:01.923501+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('0352726eb92cb8bfede18545de683bae50c26e5683d4ee658dffe90d2974a6ef', '### کامپایل و اجرا', '2026-12-21 20:01:35.071275+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('5ff1c22a470d205c752fae75523272be4a97dabe56b0b4ad35a834c250d5af0a', 'در لینوکس، macOS و PowerShell در ویندوز، می‌توانید با وارد کردن دستور `ls` در shell خود، فایل اجرایی را ببینید:', '2026-12-21 20:06:59.500127+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('42f7d8902201a90f973f29e5dd56f47ba283c899ef991ce887166c62e6d5f5fb', 'در لینوکس و macOS، دو فایل مشاهده می کنید. 

در PowerShell ویندوز، همان سه فایلی را می‌بینید که با استفاده از CMD هم دیده می‌شوند. اگر در ویندوز از CMD استفاده می‌کنید، دستور زیر را وارد کنید:', '2026-12-21 20:08:37.994663+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('084e986f7ce156e4817e56495ed17f4a421f29bc095e10c4cb972a8184cbec3f', 'اگر فایل *main.rs* شما همان برنامه‌ی «Hello, world!» باشد، خط `Hello, world!` را در ترمینال (terminal) شما چاپ می‌کند.', '2026-12-21 20:14:20.471039+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('038ea1a6c2d3576b401635ace6bf67dfa83cc7b7b8c3a50d960f6ceb7a1371d2', 'این خروجی ، فایل کد منبع با پسوند *rs.* و فایل اجرایی (*main.exe* در ویندوز، اما *main* در سایر پلتفرم‌های دیگر) را نشان می‌دهد. 

همچنین در صورت استفاده از ویندوز، فایلی حاوی اطلاعات اشکال‌زدایی (debugging information) با پسوند *pdb.* نیز نمایش داده می‌شود. 

فایل *main* یا *main.exe* را مانند زیر اجرا کنید:', '2026-12-22 05:05:59.141192+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('1d4513911586166e98bcd593d330a6266793e095a516500b5fa576e705c619d5', 'کامپایل کردن با `rustc` ، فقط برای برنامه‌های ساده کافی است ؛ هرچه پروژه‌تان بزرگ‌تر می‌شود ، می‌خواهید همه‌ی گزینه‌ها را مدیریت کنید و اشتراک‌گذاری کدتان را آسان سازید.

در ادامه ، شما را با ابزار Cargo آشنا می‌کنیم که کمک می‌کند چگونه برنامه‌های واقعی Rust بنویسید.', '2026-12-22 05:25:23.047675+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('e47e9f71e4c9628552737e94c2e92710120602f0646b2c767051977d72066a72', 'اگر با زبانی پویا مثل Ruby ، Python یا JavaScript آشناتر هستید، ممکن است عادت نداشته باشید برنامه را در دو مرحله‌ی جداگانه کامپایل و اجرا کنید. 

Rust زبان *کامپایل‌شده‌ی پیش‌ازاجرا* (ahead-of-time compiled) است؛ یعنی می‌توانید برنامه را کامپایل کنید و فایل اجرایی را به شخص دیگری بدهید تا حتی بدون نصب Rust هم آن را اجرا کند. 

اگر فایل *rb.* یا *py.* یا *js.* را به کسی بدهید، او باید به‌ترتیب پیاده‌سازی Ruby یا Python یا JavaScript را نصب داشته باشد ؛ اما در آن زبان‌ها فقط با یک دستور برنامه‌تان را کامپایل و اجرا می‌کنید. 

در طراحی زبان، همه‌چیز نوعی مصالحه (trade-off) است.', '2026-12-22 05:12:57.50334+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('f4df48cc910b98f03823ff88119d9301e86436d7e7eeaa0a7d8988be8b1839e1', 'حالا که Rust را نصب کرده‌اید، وقت آن است که اولین برنامه‌ی خود را با Rust بنویسید. 

هنگام یادگیری هر زبان جدیدی، در جامعه برنامه نویسان رسم بر این است که برنامه‌ی کوچکی بنویسند تا متن `Hello, world!` را روی صفحه‌نمایش چاپ کند؛ ما هم در این‌جا همین کار را خواهیم کرد!', '2026-12-22 05:27:44.691739+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('d1dd486329ebd80e372348299445d55a411d799ccf122e68cfb76796807c6296', 'این خط تمام کار این برنامه‌ی کوچک را انجام می‌دهد: متن را روی صفحه چاپ می‌کند. 

در اینجا ، سه نکته مهم وجود دارد که باید به آن‌ها توجه کنید.', '2026-12-22 05:31:19.857691+00', 'reviewed') ON CONFLICT DO NOTHING;


--
-- Name: projects_id_seq; Type: SEQUENCE SET; Schema: public; Owner: amir404
--

SELECT pg_catalog.setval('public.projects_id_seq', 1, true);


--
-- PostgreSQL database dump complete
--

\unrestrict keHOebT8NWCqDYQu3cGSxFNHKFLDXJSGtlL8UmuaHdMTAPsFsz3WMcyZIBleIAP

