<!-- Persian translation of ch03-01-variables-and-mutability.md. Every block is marked with the hash of its English source. Written by the publisher; do not edit by hand. -->

<!-- block 447542ee0c824164c795699c6fab72076dbd10961dd47659b326458e6707f16f -->
## متغیرها و تغییرپذیری

<!-- block d83ebfe3617915a1c7a5081d279e944b3c11497ab66db6b47c47ee428e5bffc8 -->
همان‌طور که در بخش [«ذخیره‌سازی مقادیر با متغیرها»][storing-values-with-variables]<!-- ignore --> اشاره شد ، متغیرها به‌طور پیش‌فرض تغییرناپذیر (immutable) هستند. این یکی از تلنگرهایی است که Rust به شما می‌زند تا کدهایتان را به‌گونه‌ای بنویسید که از امنیت و همروندی (concurrency) ساده‌ای که این زبان ارائه می‌دهد ، بهره‌مند شوید. 

با این حال ، هنوز هم این امکان را دارید که متغیرهای خود را تغییرپذیر (mutable) کنید. بیایید بررسی کنیم که Rust چگونه و چرا شما را به اولویت دادن به تغییرناپذیری تشویق می‌کند ، و چرا گاهی ممکن است تصمیم بگیرید از این قاعده پیروی نکنید.

<!-- block 30b4c5365ec0fabb5f828ae9fc7185d7dc7a721e0bcc00c08a7e92b6d4e9a7e2 -->
وقتی متغیری تغییرناپذیر است ، پس از آنکه مقداری به آن نسبت داده شد (bound) ، دیگر نمی‌توانید آن مقدار را تغییر دهید.

برای نشان دادن این موضوع ، با استفاده از `cargo new variables` پروژه‌ی جدیدی به نام *variables* درون دایرکتوری *projects* خود بسازید.

<!-- block b43409a3943d466f04393f86de48717124ee970b1014c7a96e05be2bd24d3c8a -->
سپس درون دایرکتوری جدید *variables* ، فایل *src/main.rs* را باز کنید و کد آن را با کدهای زیر جایگزین کنید. 

البته این کد درحال حاضر کامپایل نمی‌شود:

<!-- block ebb0dc5db82a86cb9ca177bdd9c3edf6922a1c3132c2b23fe80c727e7f707faa -->
<span class="filename">نام فایل: src/main.rs</span>
