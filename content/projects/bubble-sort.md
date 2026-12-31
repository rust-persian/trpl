---
title: "مرتب‌سازی حبابی (Bubble Sort)"
slug: "bubble-sort"
difficulty: "easy"
summary: "پیاده‌سازی گام‌به‌گام الگوریتم مرتب‌سازی حبابی به صورت جنریک برای انواع داده با بررسی چالش‌های قرض‌گرفتن در جابه‌جایی، تحلیل عملی پیچیدگی زمانی و تست‌های واحد و یکپارچه."
prerequisites:
  - "ch01-01-installation.md"
  - "ch01-03-hello-cargo.md"
  - "ch04-00-understanding-ownership.md"
  - "ch05-00-structs.md"
  - "ch06-00-enums.md"
  - "ch07-00-managing-growing-projects-with-packages-crates-and-modules.md"
  - "ch08-00-common-collections.md"
  - "ch09-00-error-handling.md"
  - "ch10-00-generics.md"
  - "ch13-00-functional-features.md"
crates: []
---

## بخش ۱: مقدمه، هدف و مفاهیم نظری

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

### ۱.6 کاربرد واقعی و دام‌های رایج

#### کاربرد واقعی

امروزه تقریباً هیچ کدی برای داده‌ی واقعی از bubble sort استفاده نمی‌کند. Wikipedia آن را «عمدتاً ابزار آموزشی» می‌داند ([Wikipedia](https://en.wikipedia.org/wiki/Cocktail_shaker_sort)). 

منبع دیگری می‌گوید برای مجموعه‌های بزرگ باید از آن پرهیز کرد و insertion sort، که پیچیدگی‌اش بیشتر نیست، معمولاً سریع‌تر است ([CodeDocs](https://codedocs.org/what-is/bubble-sort)).

> **چرا با وجود موارد بالا از bubble sort استفاده می کنیم؟** چون الگوریتمی ساده است که روی آن می‌توان اغلب ابزارهای Rust را بدون پیچیدگی الگوریتمی تمرین کرد (هدفِ تمرینی و آموزشی خوبی است!). 
>
> همچنین تحلیل پایداری، early exit و شمارش عملیات، همان مهارت‌هایی است که در ارزیابی الگوریتم‌های واقعی به کار می‌آیند. وقتی این پایه را داشته باشید، اضافه‌کردن insertion sort یا cocktail sort به کتابخانه ، کار کوچکی خواهد بود.

#### دام‌های رایج

> هشدار: عملگر `>=` به‌جای `>` ، پایداری را از بین می‌برد و جابه‌جایی‌های بی‌دلیل ایجاد می‌کند. ([masteringalgorithms](https://masteringalgorithms.com/chapters/bubble-sort.html))

> هشدار: در Rust، `n - 1` برای `usize` وقتی `n = 0` باشد دچار underflow می‌شود. در حالت debug برنامه panic می‌کند و در حالت release مقدار بزرگ اشتباهی می‌گیرد. 
>
> برای جلوگیری از این خطا، بازه‌ی گذرها را با `(1..n).rev()` می‌نویسیم، چون این بازه برای `n = 0` خالی است و نیازی به تفریق نیست.

> هشدار: `f64` پیاده‌سازی `Ord` ندارد، چون `NaN` قانون بازتابی را نقض می‌کند. مستندات `slice::sort` هم می‌گوید اگر `Ord` یک total order نباشد، ممکن است panic کند ([Rust std](https://doc.rust-lang.org/stable/src/alloc/slice.rs.html)). برای اعداد اعشاری از `total_cmp` در `bubble_sort_by` استفاده می‌کنیم.

> نکته: بدون early exit، بهترین حالت هم O(n²) می‌شود. این خطا در کدهای واقعی زیاد دیده می‌شود، و تست «آرایه‌ی مرتب فقط یک گذر دارد» این را درنظر می‌گیرد.

<!-- pagebreak -->

## بخش ۲: راه‌اندازی پروژه و اسکلت ماژول‌ها

### ۲.1 هدف این بخش

در این بخش فقط **اسکلت** پروژه را می‌سازیم:

- پوشه و `Cargo.toml` با edition 2024.
- همه‌ی فایل‌های `src` با امضای نهایی توابع و نوع‌ها.
- بدنه‌ی توابع الگوریتمی و تجزیه‌ی ورودی با `todo!()`.

بعد از این بخش، پروژه کامپایل می‌شود، اما هنوز هیچ کاری نمی‌کند. این کار عمدی است. امضاها را اول قفل می‌کنیم، تا در بخش‌های ۳ تا ۷ هر قابلیت را با TDD به آن امضا وصل کنیم و قرارداد بین بخش‌ها تغییر نکند.

### ۲.2 ساخت پروژه

دستور `cargo new` دایرکتوری پروژه را می‌سازد. با توجه به فصل [سلام ، Cargo!](/book/ch01-03-hello-cargo.html) ، این دستور `Cargo.toml` و `src/main.rs` ایجاد می‌کند. اگر `git` نصب باشد، مخزن `git` هم می‌سازد.

ما فلگ `--lib` **نمی نویسیم**، چون پروژه هم کتابخانه دارد و هم باینری. `src/lib.rs` را بعداً دستی اضافه می‌کنیم. Cargo خودش هر دو هدف (target) را پیدا می‌کند.

```sh
cargo new bubble-sort
cd bubble-sort
```

### ۲.3 فایل `Cargo.toml`

فایل `Cargo.toml` تنظیمات پکیج است. دستور `cargo new` مقداری از این فایل را خودش می‌نویسد، اما ما آن را کامل و صریح می‌کنیم. دلیل‌ها:

- `edition = "2024"`: edition یک «نسخه‌ی زبان» است که اجازه می‌دهد تغییرات ناسازگار را بدون شکستن کدهای قدیمی‌تر وارد کنیم. [پیوست E](/book/appendix-05-editions.html) این مفهوم را توضیح می‌دهد.
- `rust-version = "1.85"`: حداقل نسخه‌ی کامپایلر را مشخص می‌کند. اگر کسی نسخه‌ی قدیمی‌تر داشته باشد، Cargo پیام واضح می‌دهد، به‌جای این‌که خطای مبهم کامپایل بدهد.
- `[dependencies]` خالی: صریحاً نشان می‌دهد که این پروژه هیچ crate بیرونی ندارد.

فایل را با این محتوا جایگزین کنید:

```toml
[package]
name = "bubble-sort"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"
description = "الگوریتم مرتب‌سازی حبابی به‌عنوان کتابخانه و ابزار خط فرمان"

[dependencies]
```

> نکته: اگر `cargo new` برای شما `edition = "2024"` ننوشته باشد، همین فایل بالا را جایگزین کنید. نسخه‌های جدید Cargo معمولاً edition جدید را پیش‌فرض می‌گذارند، اما نباید به آن تکیه کنیم.

### ۲.4 ساختار پوشه‌ها

[فصل ۷](/book/ch07-01-packages-and-crates.html) توضیح می‌دهد که package می‌تواند فقط یک crate کتابخانه (`src/lib.rs`) و چند crate باینری داشته باشد. وقتی هر دو فایل `src/lib.rs` و `src/main.rs` وجود داشته باشند، دو crate با نام package ساخته می‌شود: یکی کتابخانه با نام `bubble_sort` و یکی باینری با نام `bubble-sort`.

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

> نکته: پوشه‌ی `tests/` را در بخش ۷ می‌سازیم. اگر الان فایل خالی بسازیم، `cargo test` هشدار یا رفتار غیرمنتظره نشان نمی‌دهد، اما خالی‌بودنش هم فایده‌ای ندارد.

### ۲.5 فایل `src/stats.rs`

`SortStats` آماری است که همه‌ی الگوریتم‌ها برمی‌گردانند. اگر بعداً الگوریتم جدیدی اضافه کنیم، باید همین نوع را برگرداند. CLI و بنچمارک فقط همین شکل را می‌بینند و تغییری در آن‌ها لازم نیست.

برای تعریف نوع از `struct` استفاده می‌کنیم ([فصل ۵](/book/ch05-00-structs.html)). فیلدها `pub` هستند تا از بیرون کتابخانه قابل خواندن باشند. `pub` یعنی «**قابل‌دیدن از بیرون ماژول**»، و جزئیات آن در [فصل ۷](/book/ch07-02-defining-modules-to-control-scope-and-privacy.html) آمده است.

خط `#[derive(...)]` یک attribute است که **پیاده‌سازی trait های استاندارد را خودکار می‌سازد**:

- `Debug`: برای چاپ با `{:?}` در تست‌ها و خطایابی.
- `Default`: ساختن آمار با همه‌ی مقادیر پیشفرض، توسط `SortStats::default()`. در بخش ۴ به آن نیاز داریم.
- `Clone` و `Copy`: چون هر سه فیلد از نوع `usize` هستند، کپی‌کردن ارزان است. `Copy` یعنی مقدار با انتقال مالکیت از بین نمی‌رود. مالکیت در [فصل ۴](/book/ch04-01-what-is-ownership.html) توضیح داده شده است.
- `PartialEq` و `Eq`: برای `assert_eq!` در تست‌ها.

```rust,noplayground
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SortStats {
    // تعداد گذرهای کامل. گذری که هیچ جابه‌جایی ندارد هم حساب می‌شود،
    // چون همان گذر است که توقف زودهنگام را فعال می‌کند.
    pub passes: usize,
    // تعداد مقایسه‌ی دو عنصر همسایه.
    pub comparisons: usize,
    // تعداد جابه‌جایی دو عنصر.
    pub swaps: usize,
}
```

> هشدار: در بخش ۱ گفتیم که گذر بدون جابه‌جایی هم شمرده می‌شود. اگر آن را نشماریم، برای داده‌ی نمونه `passes` برابر ۳ می‌شود، نه ۴. این قرارداد را در بخش ۴ با تست منظور می‌کنیم.

### ۲.6 فایل `src/bubble.rs`

این فایل جایی است که الگوریتم‌ها زندگی می‌کنند ؛ الان فقط امضاها را می‌نویسیم. بدنه‌ها `todo!()` هستند ؛ این ماکرو از کتابخانه‌ی استاندارد است و هنگام اجرا panic می‌کند با پیام `not yet implemented`. یعنی اگر کسی الان تابع را صدا بزند ، برنامه متوقف می‌شود. این همان نقطه‌ی شروع TDD است : در بخش ۳ اول تست می‌نویسیم، تست قرمز می‌شود، و بعد بدنه تابع را پر می‌کنیم.

سه امضا را به ترتیب توضیح می‌دهم:

**`bubble_sort<T: Ord>(items: &mut [T])`:**

- `items: &mut [T]` یک **reference قابل تغییر به slice** است. slice دادهِ بدون مالکیتِ بخشی از آرایه است ([فصل ۴](/book/ch04-03-slices.html)). مرتب‌سازی درجا ، یعنی همین اسلایس قابل تغییر را مستقیم عوض می‌کنیم، بدون ساختن آرایه‌ی جدید.
- `T: Ord` یک **trait bound** است. یعنی `T` هر نوعی می‌تواند باشد، به شرطی که trait `Ord` را پیاده‌سازی کرده باشد، یعنی مقایسه‌ی کل (total order) داشته باشد. این ایده در [فصل ۱۰](/book/ch10-00-generics.html) آمده است. نوع‌های معمولی مثل `i64`، `String` و `char` این trait را دارند، ولی `f64` ندارد، چون `NaN` ، قانون مقایسه‌ی کل را نقض می‌کند.
- خروجی `SortStats` است، یعنی آمار اجرا.

**`bubble_sort_by<T, F>(items, compare)`:**

- `F: FnMut(&T, &T) -> Ordering` یعنی `compare` یک closure است که دو reference می‌گیرد و `Ordering` برمی‌گرداند. `Ordering` یکی از سه مقدار `Less`، `Equal` یا `Greater` است و در کتابخانه‌ی استاندارد قرار دارد.
- `FnMut` (و نه `Fn`) یعنی closure می‌تواند متغیرهای بیرونی خودش را تغییر دهد، مثلاً یک شمارنده. این‌که چرا این انتخاب مهم است را در بخش ۵ توضیح می‌دهیم. closure ها و سه trait آن‌ها (`Fn`، `FnMut`، `FnOnce`) در [فصل ۱۳](/book/ch13-00-functional-features.html) آمده‌اند.

**`bubble_sort_by_key<T, K, F>(items, key)`:**

- `F: FnMut(&T) -> K` یک closure است که از هر آیتم ، یک کلید می‌گیرد.
- `K: Ord` نوع کلید است و باید قابل مقایسه باشد.
- این تابع پایداری را نشان می‌دهد، چون آیتم هایی با کلید یکسان ، ترتیب نسبی‌شان را حفظ می‌کنند.

> هشدار: در `bubble_sort_by_key` کلید را **در هر مقایسه** دوباره حساب می‌کنیم. اگر فرایند کلیدسازی سنگین باشد، این هزینه مهم است. برای داده‌ی بزرگ بهتر است کلیدها یکبار محاسبه و ذخیره شوند. این موضوع را در بخش ۵ و تمرین‌ها دوباره ذکر می کنیم.

```rust,noplayground
use std::cmp::Ordering;

use crate::stats::SortStats;

// مرتب‌سازی حبابی روی اسلایس با ترتیب طبیعی
pub fn bubble_sort<T: Ord>(items: &mut [T]) -> SortStats {
    todo!()
}

// مرتب‌سازی حبابی با تابع مقایسه‌ی دلخواه
pub fn bubble_sort_by<T, F>(items: &mut [T], compare: F) -> SortStats
where
    F: FnMut(&T, &T) -> Ordering,
{
    todo!()
}

// مرتب‌سازی حبابی بر اساس کلید
pub fn bubble_sort_by_key<T, K, F>(items: &mut [T], key: F) -> SortStats
where
    K: Ord,
    F: FnMut(&T) -> K,
{
    todo!()
}
```

### ۲.7 فایل `src/lib.rs`

`lib.rs` ریشه‌ی کتابخانه است. در این فایل دو کار انجام می‌دهیم:

1. ماژول‌های داخلی را تعریف می‌کنیم (`mod bubble;` و `mod stats;`).
2. فقط چیزهایی که می‌خواهیم عمومی باشند ، با `pub use` بیرون می‌دهیم.

دقت کن که `mod bubble;` بدون `pub` است. یعنی کاربر کتابخانه نمی‌تواند `bubble_sort::bubble::bubble_sort` را صدا بزند. فقط مسیر `bubble_sort::bubble_sort` در دسترس است. این تصمیم **مقیاس‌پذیری** است: بعداً می‌توانیم فایل‌ها را بازسازی کنیم، مثلاً `bubble.rs` را به پوشه‌ی `sorts/` ببریم، بدون این‌که کاربران کتابخانه چیزی متوجه شوند.

`pub use` یک **re-export** است: نامی را از مسیر داخلی به مسیر عمومی می‌آورد. جزئیات آن در [فصل ۷](/book/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html) آمده است.

> نکته: در `lib.rs` هیچ منطق الگوریتمی نمی‌نویسیم. این فایل فقط «ویترین» کتابخانه است. برای افزودن الگوریتم جدید (مثلاً `insertion_sort`) فقط فایل جدید و خط `pub use` اضافه می‌شود.

مستندات: خطوط `//!` در ابتدای فایل ، مستندات **کل crate** هستند و با `cargo doc` ساخته می‌شوند.

```rust,noplayground
//! # الگوریتم مرتب سازی حبابی (Bubble Sort algorithm)
//! 
//! این کتابخانه هیچ کریت خارجی ندارد و کاملا با کتابخانه استاندارد نوشته شده است

mod bubble;
mod stats;

pub use bubble::{bubble_sort, bubble_sort_by, bubble_sort_by_key};
pub use stats::SortStats;
```

### ۲.8 فایل `src/input.rs`

این فایل مسئول تبدیل آرگومان‌های متنی خط فرمان به تنظیمات برنامه است. دلیل قرار گرفتن آن در **باینری**:

- تجزیه‌ی آرگومان‌ها فقط به CLI مربوط است. کتابخانه نباید از ساختار آرگومان‌های برنامه‌ی ما خبر داشته باشد.
- اگر بعداً ورودی از فایل یا `stdin` بیاید، فقط این فایل و `main.rs` تغییر می‌کنند.

در این فایل سه چیز تعریف می‌کنیم:

**`InputError`:** یک `enum` است که همه‌ی خطاهای ممکن را به‌صورت type واحد بیان می‌کند. [فصل ۶](/book/ch06-00-enums.html) enum و `match` را توضیح می‌دهد. variant `InvalidNumber(String)` مقدار خطاساز را هم نگه می‌دارد تا پیام خطا بتواند آن را نشان دهد. در بخش ۶ این enum را با `Display` و `std::error::Error` کامل می‌کنیم.

**`Config`:** یک struct است که نتیجه‌ی تجزیه را نگه می‌دارد: فلگی (flag) برای نزولی بودن و لیست عددها. نوع `Vec<i64>` را به‌خاطر این انتخاب کرده‌ایم که عدد منفی هم قبول شود. `Vec` را در [فصل ۸](/book/ch08-00-common-collections.html) می‌بینیم.

**`parse_args`:** تابعی است که هر چیزی را که بتوان به iterator  از نوع `String` تبدیل کرد، می‌گیرد. `IntoIterator<Item = String>` یعنی ورودی می‌تواند `std::env::args().skip(1)` باشد، یا یک `Vec<String>` در تست. این کار باعث می‌شود تجزیه بدون متغیر محیطی واقعی قابل تست باشد. iterator ها در [فصل ۱۳](/book/ch13-02-iterators.html) آمده‌اند.

خروجی `Result<Config, InputError>` است. `Result` مفهوم «موفقیت یا خطا» را بیان می‌کند و در [فصل ۹](/book/ch09-00-error-handling.html) توضیح داده شده است.

```rust,noplayground
//! تبدیل آرگومان‌های خط فرمان به تنظیمات برنامه.

/// خطاهایی که هنگام خواندن ورودی ممکن است رخ دهند.
#[derive(Debug, PartialEq, Eq)]
pub enum InputError {
    /// هیچ عددی به برنامه داده نشده است
    NoNumbers,
    /// یکی از آرگومان‌ها ، عدد صحیح معتبر نیست
    InvalidNumber(String),
}

/// تنظیمات اجرای برنامه که از آرگومان‌های خط فرمان ساخته می‌شود.
#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    /// مرتب سازی نزولی است یا صعودی؟
    pub descending: bool,
    /// اعدادی که باید مرتب شوند
    pub numbers: Vec<i64>,
}

/// آرگومان‌های خط فرمان را تجزیه می‌کند
pub fn parse_args<I>(args: I) -> Result<Config, InputError>
where
    I: IntoIterator<Item = String>,
{
    todo!()
}
```

### ۲.9 فایل `src/main.rs`

`main.rs` نقطه‌ی ورود برنامه است. الان فقط دو کار دارد: اعلام ماژول `input` و تابع `main` با `todo!()`.

`mod input;` به Rust می‌گوید که محتوای ماژول را از فایل `src/input.rs` بخواند ([فصل ۷](/book/ch07-05-separating-modules-into-different-files.html)). بدون این خط، `input.rs` اصلاً کامپایل نمی‌شود.

`fn main()` بدون مقدار برگشتی یعنی برنامه با کد خروج `0` تمام می‌شود، مگر panic کند. در بخش ۷ آن را به `std::process::ExitCode` تبدیل می‌کنیم تا خطای ورودی کد خروج `1` بدهد.

```rust,noplayground
mod input;

fn main() {
    todo!()
}
```

### ۲.10 بررسی کامپایل

قبل از اجرای `cargo check`، کد را با `cargo fmt` فرمت کنید. این ابزار استاندارد Rust است و کد را طبق استایلی یکسان می‌نویسد.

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

> هشدار: هیچ‌کدام از این هشدارها را با `#[allow(...)]` خاموش نکنید. این کار باعث می‌شود وقتی واقعاً مشکلی پیش آمد، آن را نبینید. هشدارها موقتی‌اند و با پیشرفت پروژه خودشان حل می‌شوند.

حالا `cargo test` را اجرا کنید. هنوز تستی نداریم، پس باید بدون خطا تمام شود:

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

<!-- pagebreak -->

## بخش ۳: الگوریتم پایه با TDD

### ۳.1 هدف این بخش

در نقشه‌ی اولیه ، الگوریتم پایه بدون آمار تعریف شده بود. بخش ۱.۱ اما می‌گوید همه‌ی توابع الگوریتم `SortStats` برمی‌گردانند. تصمیم نهایی همین است: **همه‌ی توابع `SortStats` برمی‌گردانند.** 

دلیلش این است که CLI ، بنچمارک و الگوریتم‌های آینده باید شکلی مشترک داشته باشند. فعلا `bubble_sort` مقدار پیشفرض `SortStats::default()` برمی‌گرداند و این مقدار در تست‌های این بخش بررسی نمی‌شود.

### ۳.2 طراحی تست‌ها

تست‌ها داخل همان فایل `src/bubble.rs` و درون ماژول جداگانه نوشته می‌شوند. 

تابع با attribute `#[test]` تست می‌شود ، و `cargo test` همه‌ی توابع با این attribute را اجرا می‌کند ([فصل ۱۱](/book/ch11-01-writing-tests.html)). 

ماژول تست با `#[cfg(test)]` علامت‌گذاری می‌شود ؛ یعنی این کد فقط هنگام `cargo test` کامپایل می‌شود و درون باینری نهایی نیست.

داخل ماژول تست `use super::*;` می‌نویسیم تا تابع `bubble_sort` و `SortStats` از فایل بالایی در دسترس باشند.

برای مقایسه‌ی نتیجه از `assert_eq!` استفاده می‌کنیم. طبق [فصل ۱۱](/book/ch11-01-writing-tests.html)، این ماکرو از `==` استفاده می‌کند و برای نمایش خطا از `Debug` کمک می‌گیرد. پس نوع‌هایی که با آن مقایسه می‌شوند باید `PartialEq` و `Debug` داشته باشند. `Vec<i32>` ، `[i32]` و `&str` همه این شرط‌ها را دارند.

> فایل `src/bubble.rs` در این مرحله فقط تست‌ها را دارد و بدنه‌ی `bubble_sort` هنوز `todo!()` است. دو تابع `bubble_sort_by` و `bubble_sort_by_key` هم بدون تغییر می‌مانند.

```rust,noplayground
use crate::stats::SortStats;

pub fn bubble_sort<T: Ord>(items: &mut [T]) -> SortStats {
    todo!()
}

pub fn bubble_sort_by<T, F>(items: &mut [T], compare: F) -> SortStats
where
    F: FnMut(&T, &T) -> std::cmp::Ordering,
{
    todo!()
}

pub fn bubble_sort_by_key<T, K, F>(items: &mut [T], key: F) -> SortStats
where
    K: Ord,
    F: FnMut(&T) -> K,
{
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubble_sort_empty_slice_stays_empty() {
        let mut items: Vec<i32> = Vec::new();
        bubble_sort(&mut items);
        assert!(items.is_empty());
    }

    #[test]
    fn bubble_sort_single_element_stays_the_same() {
        let mut items = vec![7];
        bubble_sort(&mut items);
        assert_eq!(items, [7]);
    }

    #[test]
    fn bubble_sort_sorts_mixed_values() {
        let mut items = vec![5, 3, 8, 1, 3];
        bubble_sort(&mut items);
        assert_eq!(items, [1, 3, 3, 5, 8]);
    }

    #[test]
    fn bubble_sort_handles_duplicates() {
        let mut items = vec![2, 1, 2, 1];
        bubble_sort(&mut items);
        assert_eq!(items, [1, 1, 2, 2]);
    }

    #[test]
    fn bubble_sort_keeps_sorted_input_unchanged() {
        let mut items = vec![1, 2, 3, 4, 5, 6];
        bubble_sort(&mut items);
        assert_eq!(items, [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn bubble_sort_sorts_reversed_input() {
        let mut items = vec![6, 5, 4, 3, 2, 1];
        bubble_sort(&mut items);
        assert_eq!(items, [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn bubble_sort_sorts_strings_too() {
        let mut items = vec!["zahra", "amir", "maryam", "ali", "mehdi", "amin"];
        bubble_sort(&mut items);
        assert_eq!(items, ["ali", "amin", "amir", "maryam", "mehdi", "zahra"]);
    }
}
```

> **نکته:** در تست‌ها `Vec` را به `bubble_sort` می‌دهیم، اما تابع `&mut [T]` می‌خواهد. کامپایلر این تبدیل را خودکار انجام می‌دهد و به آن deref coercion می‌گویند. یعنی `&mut Vec<T>` به `&mut [T]` تبدیل می‌شود، بدون این‌که کد ما چیزی بنویسد.

### ۳.3 مرحله‌ی قرمز: اجرای تست‌ها قبل از پیاده‌سازی

حالا تست‌ها را اجرا می‌کنیم. فیلتر `bubble::tests` فقط تست‌های همین ماژول را اجرا می‌کند:

```sh
cargo test bubble::tests
```

خروجی باید قرمز باشد، چون `bubble_sort` هنوز `todo!()` است:

```console
cargo test bubble::tests
   Compiling bubble-sort v0.1.0 (/home/ashereshteh/projects/trpl-projects/projects/000001-bubble-sort)
warning: unused variable: `items`
 --> projects/000001-bubble-sort/src/bubble.rs:3:28
  |
3 | pub fn bubble_sort<T: Ord>(items: &mut [T]) -> SortStats {
  |                            ^^^^^ help: if this is intentional, prefix it with an underscore: `_items`
  |
  = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `items`
 --> projects/000001-bubble-sort/src/bubble.rs:7:29
  |
7 | pub fn bubble_sort_by<T, F>(items: &mut [T], compare: F) -> SortStats
  |                             ^^^^^ help: if this is intentional, prefix it with an underscore: `_items`

warning: unused variable: `compare`
 --> projects/000001-bubble-sort/src/bubble.rs:7:46
  |
7 | pub fn bubble_sort_by<T, F>(items: &mut [T], compare: F) -> SortStats
  |                                              ^^^^^^^ help: if this is intentional, prefix it with an underscore: `_compare`

warning: unused variable: `items`
  --> projects/000001-bubble-sort/src/bubble.rs:14:36
   |
14 | pub fn bubble_sort_by_key<T, K, F>(items: &mut [T], key: F) -> SortStats
   |                                    ^^^^^ help: if this is intentional, prefix it with an underscore: `_items`

warning: unused variable: `key`
  --> projects/000001-bubble-sort/src/bubble.rs:14:53
   |
14 | pub fn bubble_sort_by_key<T, K, F>(items: &mut [T], key: F) -> SortStats
   |                                                     ^^^ help: if this is intentional, prefix it with an underscore: `_key`

warning: `bubble-sort` (lib) generated 5 warnings (run `cargo fix --lib -p bubble-sort` to apply 5 suggestions)
warning: unused variable: `items`
  --> projects/000001-bubble-sort/src/input.rs:22:22
   |
22 | pub fn parse_args<I>(items: I) -> Result<Config, InputError>
   |                      ^^^^^ help: if this is intentional, prefix it with an underscore: `_items`
   |
   = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: enum `InputError` is never used
 --> projects/000001-bubble-sort/src/input.rs:5:10
  |
5 | pub enum InputError {
  |          ^^^^^^^^^^
  |
  = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: struct `Config` is never constructed
  --> projects/000001-bubble-sort/src/input.rs:14:12
   |
14 | pub struct Config {
   |            ^^^^^^

warning: function `parse_args` is never used
  --> projects/000001-bubble-sort/src/input.rs:22:8
   |
22 | pub fn parse_args<I>(items: I) -> Result<Config, InputError>
   |        ^^^^^^^^^^

warning: `bubble-sort` (bin "bubble-sort" test) generated 4 warnings (run `cargo fix --bin "bubble-sort" -p bubble-sort --tests` to apply 1 suggestion)
warning: `bubble-sort` (lib test) generated 5 warnings (5 duplicates)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.77s
     Running unittests src/lib.rs (target/debug/build/bubble-sort/69a2941f56886282/out/bubble_sort-69a2941f56886282)

running 7 tests
test bubble::tests::bubble_sort_empty_slice_stays_empty ... FAILED
test bubble::tests::bubble_sort_handles_duplicates ... FAILED
test bubble::tests::bubble_sort_single_element_stays_the_same ... FAILED
test bubble::tests::bubble_sort_keeps_sorted_input_unchanged ... FAILED
test bubble::tests::bubble_sort_sorts_mixed_values ... FAILED
test bubble::tests::bubble_sort_sorts_strings_too ... FAILED
test bubble::tests::bubble_sort_sorts_reversed_input ... FAILED

failures:

---- bubble::tests::bubble_sort_empty_slice_stays_empty stdout ----

thread 'bubble::tests::bubble_sort_empty_slice_stays_empty' (173168) panicked at projects/000001-bubble-sort/src/bubble.rs:4:5:
not yet implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- bubble::tests::bubble_sort_handles_duplicates stdout ----

thread 'bubble::tests::bubble_sort_handles_duplicates' (173169) panicked at projects/000001-bubble-sort/src/bubble.rs:4:5:
not yet implemented

---- bubble::tests::bubble_sort_single_element_stays_the_same stdout ----

thread 'bubble::tests::bubble_sort_single_element_stays_the_same' (173171) panicked at projects/000001-bubble-sort/src/bubble.rs:4:5:
not yet implemented

---- bubble::tests::bubble_sort_keeps_sorted_input_unchanged stdout ----

thread 'bubble::tests::bubble_sort_keeps_sorted_input_unchanged' (173170) panicked at projects/000001-bubble-sort/src/bubble.rs:4:5:
not yet implemented

---- bubble::tests::bubble_sort_sorts_mixed_values stdout ----

thread 'bubble::tests::bubble_sort_sorts_mixed_values' (173172) panicked at projects/000001-bubble-sort/src/bubble.rs:4:5:
not yet implemented

---- bubble::tests::bubble_sort_sorts_strings_too stdout ----

thread 'bubble::tests::bubble_sort_sorts_strings_too' (173174) panicked at projects/000001-bubble-sort/src/bubble.rs:4:5:
not yet implemented

---- bubble::tests::bubble_sort_sorts_reversed_input stdout ----

thread 'bubble::tests::bubble_sort_sorts_reversed_input' (173173) panicked at projects/000001-bubble-sort/src/bubble.rs:4:5:
not yet implemented


failures:
    bubble::tests::bubble_sort_empty_slice_stays_empty
    bubble::tests::bubble_sort_handles_duplicates
    bubble::tests::bubble_sort_keeps_sorted_input_unchanged
    bubble::tests::bubble_sort_single_element_stays_the_same
    bubble::tests::bubble_sort_sorts_mixed_values
    bubble::tests::bubble_sort_sorts_reversed_input
    bubble::tests::bubble_sort_sorts_strings_too

test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

برای بقیه‌ی تست‌ها هم همان پیام `not yet implemented` تکرار می‌شود. شماره‌ی خط ممکن است روی سیستم شما فرق کند. 

هشدارهای مربوط به `unused variable` در دو تابع `bubble_sort_by` و `bubble_sort_by_key` هم در خروجی کامپایل دیده می‌شوند. این هشدارها عمدی‌اند و تا بخش ۵ باقی می‌مانند.

این مرحلهِ قرمز **درست** است ؛ تست‌ها رفتار مورد انتظار را تعریف کرده‌اند و کد ما هنوز منطق موردنظر را ندارد.

### ۳.4 مرحله‌ی سبز اول: پیاده‌سازی ساده و خطادار

اولین پیاده‌سازی را عمداً به شکل ساده‌ی `0..n - 1` می‌نویسیم. این نسخه برای بیشتر ورودی‌ها درست است، ولی حالت خالی را خراب می‌کند. هدف این است که ببینیم تست حالت مرزی واقعاً این خطا را می‌گیرد.

فقط تابع `bubble_sort` تغییر می‌کند. بقیه‌ی فایل مثل مرحله‌ی قبل است.

```rust,noplayground
pub fn bubble_sort<T: Ord>(items: &mut [T]) -> SortStats {
    let n = items.len();

    for pass in 0..n - 1 {
        for i in 0..n - 1 - pass {
            if items[i] > items[i + 1] {
                items.swap(i, i + 1);
            }
        }
    }

    SortStats::default()
}
```

دوباره تست‌ها را اجرا کنید:

```sh
cargo test bubble::tests
```

```console
cargo test bubble::tests
   Compiling bubble-sort v0.1.0 (/home/ashereshteh/projects/trpl-projects/projects/000001-bubble-sort)
warning: unused variable: `items`
  --> projects/000001-bubble-sort/src/bubble.rs:17:29
   |
17 | pub fn bubble_sort_by<T, F>(items: &mut [T], compare: F) -> SortStats
   |                             ^^^^^ help: if this is intentional, prefix it with an underscore: `_items`
   |
   = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `compare`
  --> projects/000001-bubble-sort/src/bubble.rs:17:46
   |
17 | pub fn bubble_sort_by<T, F>(items: &mut [T], compare: F) -> SortStats
   |                                              ^^^^^^^ help: if this is intentional, prefix it with an underscore: `_compare`

warning: unused variable: `items`
  --> projects/000001-bubble-sort/src/bubble.rs:24:36
   |
24 | pub fn bubble_sort_by_key<T, K, F>(items: &mut [T], key: F) -> SortStats
   |                                    ^^^^^ help: if this is intentional, prefix it with an underscore: `_items`

warning: unused variable: `key`
  --> projects/000001-bubble-sort/src/bubble.rs:24:53
   |
24 | pub fn bubble_sort_by_key<T, K, F>(items: &mut [T], key: F) -> SortStats
   |                                                     ^^^ help: if this is intentional, prefix it with an underscore: `_key`

warning: `bubble-sort` (lib) generated 4 warnings (run `cargo fix --lib -p bubble-sort` to apply 4 suggestions)
warning: unused variable: `items`
  --> projects/000001-bubble-sort/src/input.rs:22:22
   |
22 | pub fn parse_args<I>(items: I) -> Result<Config, InputError>
   |                      ^^^^^ help: if this is intentional, prefix it with an underscore: `_items`
   |
   = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: enum `InputError` is never used
 --> projects/000001-bubble-sort/src/input.rs:5:10
  |
5 | pub enum InputError {
  |          ^^^^^^^^^^
  |
  = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: struct `Config` is never constructed
  --> projects/000001-bubble-sort/src/input.rs:14:12
   |
14 | pub struct Config {
   |            ^^^^^^

warning: function `parse_args` is never used
  --> projects/000001-bubble-sort/src/input.rs:22:8
   |
22 | pub fn parse_args<I>(items: I) -> Result<Config, InputError>
   |        ^^^^^^^^^^

warning: `bubble-sort` (bin "bubble-sort" test) generated 4 warnings (run `cargo fix --bin "bubble-sort" -p bubble-sort --tests` to apply 1 suggestion)
warning: `bubble-sort` (lib test) generated 4 warnings (4 duplicates)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.71s
     Running unittests src/lib.rs (target/debug/build/bubble-sort/69a2941f56886282/out/bubble_sort-69a2941f56886282)

running 7 tests
test bubble::tests::bubble_sort_empty_slice_stays_empty ... FAILED
test bubble::tests::bubble_sort_handles_duplicates ... ok
test bubble::tests::bubble_sort_keeps_sorted_input_unchanged ... ok
test bubble::tests::bubble_sort_single_element_stays_the_same ... ok
test bubble::tests::bubble_sort_sorts_reversed_input ... ok
test bubble::tests::bubble_sort_sorts_mixed_values ... ok
test bubble::tests::bubble_sort_sorts_strings_too ... ok

failures:

---- bubble::tests::bubble_sort_empty_slice_stays_empty stdout ----

thread 'bubble::tests::bubble_sort_empty_slice_stays_empty' (222604) panicked at projects/000001-bubble-sort/src/bubble.rs:6:20:
attempt to subtract with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    bubble::tests::bubble_sort_empty_slice_stays_empty

test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

6 تست سبز شدند و تست حالت خالی قرمز ماند. علت این است که برای `n = 0` ، عبارت `n - 1` در `0..n - 1` نوع `usize` منفی می شود ؛ در حالت debug این سرریز panic می‌کند. اگر همین کد را در حالت release اجرا می‌کردیم، سرریز بی‌صدا رخ می‌داد و برنامه به خطای دیگری می‌رسید یا رفتار اشتباه نشان می‌داد.

> **هشدار:** اگر تستِ حالتِ خالی را نداشتیم ، این باگ تا زمانی که کسی slice خالی به تابع بدهد ، پنهان می‌ماند ؛ این یکی از دلایلی است که حالت‌های مرزی را درون خود تست‌ها نگه می‌داریم.

### ۳.5 مرحله‌ی سبز نهایی: بازه‌ی `(1..n).rev()`

حالا نسخه‌ی درست را می‌نویسیم. حلقه‌ی بیرونی را `end` نامگذاری می کنیم و بازه‌ی آن را `(1..n).rev()` قرار می دهیم. حلقه‌ی داخلی از `0` تا `end` می باشد.

این نسخه برای `n = 0` و `n = 1` هیچ حلقه‌ای اجرا نمی‌کند، بدون این‌که لازم باشد شرط خاصی بنویسیم. همچنین `end` همیشه بین `1` و `n - 1` است، پس `i + 1` هرگز از اندیس آخر بیشتر نمی‌شود.

فایل کامل `src/bubble.rs` را با نسخه‌ی نهایی این بخش جایگزین کنید:

```rust
use std::cmp::Ordering;

use crate::stats::SortStats;

/// مرتب‌سازی حبابی درجا روی یک slice با ترتیب طبیعی `Ord`.
///
/// نتیجه‌ی مرتب‌شده در خود `items` نوشته می‌شود. آمار اجرا برمی‌گردد؛
/// در این بخش هنوز مقدار صفر است و شمارش واقعی در بخش ۴ اضافه می‌شود.
pub fn bubble_sort<T: Ord>(items: &mut [T]) -> SortStats {
    let n = items.len();

    for end in (1..n).rev() {
        for i in 0..end {
            if items[i] > items[i + 1] {
                items.swap(i, i + 1);
            }
        }
    }

    SortStats::default()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_slice_stays_empty() {
        let mut items: Vec<i32> = Vec::new();
        bubble_sort(&mut items);
        assert!(items.is_empty());
    }

    #[test]
    fn single_element_stays_the_same() {
        let mut items = vec![7];
        bubble_sort(&mut items);
        assert_eq!(items, [7]);
    }

    #[test]
    fn sorts_mixed_values() {
        let mut items = vec![5, 3, 8, 1, 3];
        bubble_sort(&mut items);
        assert_eq!(items, [1, 3, 3, 5, 8]);
    }

    #[test]
    fn handles_duplicates() {
        let mut items = vec![2, 1, 2, 1];
        bubble_sort(&mut items);
        assert_eq!(items, [1, 1, 2, 2]);
    }

    #[test]
    fn keeps_sorted_input_unchanged() {
        let mut items = vec![1, 2, 3, 4];
        bubble_sort(&mut items);
        assert_eq!(items, [1, 2, 3, 4]);
    }

    #[test]
    fn sorts_reversed_input() {
        let mut items = vec![4, 3, 2, 1];
        bubble_sort(&mut items);
        assert_eq!(items, [1, 2, 3, 4]);
    }

    #[test]
    fn sorts_strings_too() {
        let mut items = vec!["pear", "apple", "fig"];
        bubble_sort(&mut items);
        assert_eq!(items, ["apple", "fig", "pear"]);
    }
}
```

دوباره تست‌ها را اجرا کن:

```sh
cargo test bubble::tests
```

```console
$ cargo test bubble::tests
running 7 tests
test bubble::tests::empty_slice_stays_empty ... ok
test bubble::tests::single_element_stays_the_same ... ok
test bubble::tests::sorts_mixed_values ... ok
test bubble::tests::handles_duplicates ... ok
test bubble::tests::keeps_sorted_input_unchanged ... ok
test bubble::tests::sorts_reversed_input ... ok
test bubble::tests::sorts_strings_too ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

همه‌ی هفت تست سبز شدند. هشدارهای مربوط به `bubble_sort` هم دیگر نیستند، چون پارامتر `items` حالا استفاده می‌شود.

### ۳.۸ بازبینی و refactor کوچک

**چرا `swap` و نه جابه‌جایی دستی؟** نوشتن `let tmp = items[i]; items[i] = items[i + 1]; items[i + 1] = tmp;` ممکن است، ولی برای نوع‌هایی مثل `String` باعث انتقال یا کپی‌های اضافی می‌شود. متد `swap` دو عنصر را بدون کپی و بدون اشتباه روی اندیس‌ها عوض می‌کند. نام آن هم خواناتر است.

**چرا `end` و نه `pass`؟** نام `end` می‌گوید حلقه‌ی بیرونی تا کجای آرایه را در نظر دارد. وقتی `end` از `n - 1` به `1` می‌رود، هر گذر یک خانه کوتاه‌تر می‌شود، چون عنصر بزرگ‌تر به انتهای ناحیه‌ی مرتب رسیده است. این نام با توضیح الگوریتم هم‌خوان است.

**مرز بازه‌ها:** `(1..n).rev()` برای `n = 2` فقط `end = 1` می‌دهد. پس یک گذر و یک مقایسه انجام می‌شود. این درست است، چون دو عنصر فقط یک مقایسه لازم دارند.

**این نسخه چند گذر انجام می‌دهد؟** همیشه `n - 1` گذر. برای ورودی مرتب هم همین تعداد گذر انجام می‌شود، و این بهینه نیست. در بخش ۴ با early exit این را بهبود می‌دهیم و گذر بدون جابه‌جایی را هم می‌شماریم.

**آیا این تابع هنوز آمار واقعی دارد؟** نه. `SortStats::default()` یعنی هر سه فیلد صفرند. بخش ۴ اولین تست آمار را می‌نویسد و آن تست قرمز می‌شود. بعد شمارنده‌ها را اضافه می‌کنیم.

**بررسی قالب‌بندی:** قبل از ادامه `cargo fmt` را اجرا کن تا کد با سبک استاندارد Rust یکسان بماند:

```sh
cargo fmt
```

این دستور خروجی‌ای چاپ نمی‌کند اگر فایل‌ها از قبل درست باشند. بعد از آن `cargo test bubble::tests` باید همچنان سبز بماند.

> **نکته:** در حلقه‌ی داخلی از `0..end` استفاده کردیم و نه `0..=end`. اگر `=` اضافه کنیم، برای `end = n - 1` به `items[n]` می‌رسیم و برنامه با index out of bounds متوقف می‌شود. برای این‌که این اشتباه را نبینی، تست‌ها هم بررسی می‌کنند که اندیس‌ها درست باشند.
