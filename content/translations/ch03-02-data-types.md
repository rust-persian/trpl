<!-- Persian translation of ch03-02-data-types.md. Every block is marked with the hash of its English source. Written by the publisher; do not edit by hand. -->

<!-- block d3c068d4381e56fa1886e775d00b496193c668d1ccd07b161ce3feeab8542d44 -->
## انواعِ داده

<!-- block 3d34c1fbc895ceddbfde4c0288604c3fa4e19c6bab2b9463a542885c86467813 -->
هر مقدار در Rust دارای *نوع داده‌ی* مشخصی است که به Rust می‌گوید چه نوع داده‌ای تعیین شده تا بداند چگونه باید با آن داده کار کند.

ما دو زیرمجموعه از انواعِ داده را بررسی خواهیم کرد: اسکالر (scalar) و مرکب (compound).

<!-- block 046a0a3566912e450e72458ae1c170b749d210ae1da4881735dc4e8136de437a -->
به یاد داشته باشید که Rust زبانی با *نوع‌بندی ایستا* (statically typed) است ؛ به این معنی که باید نوعِ همه‌ی متغیرها را در زمان کامپایل (compile time) بداند.

کامپایلر (compiler) معمولا می‌تواند بر اساسِ مقدار و نحوه‌یِ استفاده از آن ، نوعِ موردنظر ما را استنتاج کند. 

در مواردی که چندین نوع مختلف امکان‌پذیر است — مانند زمانی که در بخش [«مقایسه‌ی حدس با عدد مخفی»][comparing-the-guess-to-the-secret-number]<!-- ignore --> از فصل ۲ که نوعِ `String` را با استفاده از `parse` به نوعِ عددی تبدیل کردیم — باید تعریفِ نوع (type annotation) اضافه کنیم ، مانند این:

<!-- block 425842bc2f39f89625d44e6923b0dbfb011b57efd592b4978a23b622c66454bd -->
اگر تعریفِ نوع `: u32` که در کدِ قبلی نشان داده شد اضافه نکنیم ، Rust خطای زیر را نمایش می‌دهد ؛ به این معنی که کامپایلر برای این‌که بداند می‌خواهیم از چه نوعی استفاده کنیم ، به اطلاعاتِ بیشتری از سوی ما نیاز دارد:

<!-- block 6ee9d22ebeb3e7e6ac63b0540d2ff8269eb5df6950665baa7d18c6dbabcb6768 -->
برای سایرِ انواعِ داده ، تعریف هایِ نوعِ متفاوتی خواهید دید.

<!-- block 411a317973149c5ba85690eb4ff91d2f0fabe44acdd3423827e8d7dbea58feb1 -->
### انواعِ اسکالر

<!-- block ebb0dc5db82a86cb9ca177bdd9c3edf6922a1c3132c2b23fe80c727e7f707faa -->
<span class="filename">نام فایل: src/main.rs</span>
