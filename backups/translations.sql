--
-- PostgreSQL database dump
--

\restrict KIe3vak469c0qlg4IwBAHML7usVbopYAP56e1zfFpzWmRVEO8YIr3JxJNxXhK40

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
-- Data for Name: translations; Type: TABLE DATA; Schema: public; Owner: amir404
--

INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('b1654beb66baeb88aa1b5dacafba71fa0c0c81e19510d959534b8be75c819d69', '# زبان برنامه نویسی Rust', '2026-12-17 15:22:06.782866+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('9fe798177006e6b45865a0274f6542bf06d52ed62661eec81295b57c9a54d82e', '*نوشته شده توسط: Steve Klabnik ، Carol Nichols و Chris Krycho با مشارکت جامعه  Rust*', '2026-12-17 15:24:58.683126+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('179876d39796faae8c197d0473caab824919c87efcd52f9f9b889e67fb190c87', 'این نسخه از متن فرض می‌کند که شما از Rust نسخهٔ 1.99.1 (منتشرشده در 2026-10-15) یا نسخه‌های جدیدتر استفاده می‌کنید. همچنین باید در فایل *Cargo.toml* همهٔ پروژه‌هایتان مقدار `edition = "2024"` را تنظیم کرده باشید. با این کار، پروژه‌ها از اصطلاحات یا الگوهای نگارشی (idioms) رایج ویرایش (edition) ۲۰۲۴ زبان Rust استفاده می‌کنند. برای دستورالعمل نصب یا به‌روزرسانی Rust، [بخش «نصب» فصل ۱][install]<!-- ignore --> را ببینید و برای اطلاعات دربارهٔ ویرایش‌ها، [پیوست E][appendix-e]<!-- ignore --> را مطالعه کنید.', '2026-12-17 18:48:01.256222+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('d160c8a8ce6edbc84d441907e5bfaf03e7753b002c65bd05a2a86ab15181203b', 'این متن در [نسخه‌ی کتاب چاپی و کتاب الکترونیکی از انتشارات No Starch Press][nsprust] در دسترس است.', '2026-12-17 19:17:30.336796+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('a5cef94d7828fe756141f3b6d70bec92ac9d92639655c527a488484aaf48894e', 'نسخه‌ی HTML (وب) این کتاب به‌صورت آنلاین در [https://doc.rust-lang.org/stable/book](https://doc.rust-lang.org/stable/book) در دسترس است. اگر Rust را با `rustup` نصب کرده باشید، می‌توانید کتاب را به‌صورت آفلاین هم داشته باشید. برای باز کردن آن، دستور `rustup doc --book` را اجرا کنید.', '2026-12-17 18:53:37.108139+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('3caa93daa75fb5cc0925dcfc689e60d87bf1aba8b82c775e57e38ce9c769a034', 'چند [ترجمه‌ی][translations] دیگر که توسط جامعه‌ی کاربران تهیه شده‌اند نیز در دسترس هستند.', '2026-12-17 19:07:10.046756+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('ea3cec73fc9dcc9abec1920d696b1821db73441614a49250ad37884b01f41812', '> 
> **🚨 به دنبال تجربه‌ی یادگیری تعاملی‌تر هستید؟ نسخه‌ی متفاوتی از کتاب Rust را امتحان کنید؛ با امکاناتی شامل آزمون‌های کوتاه (quizzes)، هایلایت‌کردن متن، تصویرسازی‌ها و موارد دیگر**: <https://rust-book.cs.brown.edu>', '2026-12-17 19:40:52.27864+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('69a1be54a311272c47f0846ca762d997cfe0cb719a7164cdf6cf79ce372fdcf0', '# پیش‌گفتار', '2026-12-17 19:45:01.547513+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('eba530e8e0cad6d84c18aa3b0860fb44a29a068ef6b712f0768786cd6fab3501', 'وقتی کمی به گذشته نگاه می‌کنیم، واقعاً شگفت‌انگیز است که زبان برنامه‌نویسی Rust از اولین انتشار پایدارش در سال ۲۰۱۵ تا امروز چه راه درازی پیموده است. در آن زمان، Rust توسط **جامعه‌ی کاربران (community)** کوچکی از علاقه‌مندان پرورش می‌یافت، درون Mozilla رشد می‌کرد و آهسته اما پیوسته توجه‌ها را به خود جلب می‌کرد. امروز، کمی بیش از یک دهه بعد، Rust یکی از محبوب‌ترین و پرتقاضاترین زبان‌های برنامه‌نویسی جهان است.

 آیا اجتناب‌ناپذیر بود زبانی که روزگاری محدود به حوزه‌ای خاص بود، بتواند جای پای محکمی در **برنامه‌نویسی سیستمی (systems programming)** پیدا کند؟ شاید با گذشت زمان و با توجه به ویژگی‌های عالی Rust، بله. اما گسترش سریع و استقبال جهانی از Rust برای بسیاری از ما غافلگیرکننده بود.

Rust بیش از پیش در جاهایی ظاهر می‌شود که هیچ‌کس انتظارش را نداشت ؛ و پشت هر یک از این کاربردها، جامعه‌ی کاربرانی از نوآوران حضور دارند که دست‌به‌دست هم داده‌اند تا به کمک Rust همه‌چیز را بهتر کنند.', '2026-12-18 08:11:26.996229+00', 'reviewed') ON CONFLICT DO NOTHING;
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


--
-- PostgreSQL database dump complete
--

\unrestrict KIe3vak469c0qlg4IwBAHML7usVbopYAP56e1zfFpzWmRVEO8YIr3JxJNxXhK40

