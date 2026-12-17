--
-- PostgreSQL database dump
--

\restrict 0A20MUG0OUBbJrW8R03OgiyqZCnUTY0e8xp4kXUyWnxbQOmECsUVuxcoaHUzbYj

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
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('ea3cec73fc9dcc9abec1920d696b1821db73441614a49250ad37884b01f41812', '> 
> **🚨 به دنبال تجربه‌ی یادگیری تعاملی‌تر هستید؟ نسخه‌ی متفاوتی از کتاب Rust را امتحان کنید؛ با امکاناتی شامل: آزمون‌های کوتاه (quizzes)، هایلایت‌کردن متن، تصویرسازی‌ها و موارد دیگر**: <https://rust-book.cs.brown.edu>', '2026-12-17 19:27:43.988398+00', 'reviewed') ON CONFLICT DO NOTHING;
INSERT INTO public.translations (hash, body, updated_at, status) VALUES ('3caa93daa75fb5cc0925dcfc689e60d87bf1aba8b82c775e57e38ce9c769a034', 'چند [ترجمه‌ی][translations] دیگر که توسط جامعه‌ی کاربران تهیه شده‌اند نیز در دسترس هستند.', '2026-12-17 19:07:10.046756+00', 'reviewed') ON CONFLICT DO NOTHING;


--
-- PostgreSQL database dump complete
--

\unrestrict 0A20MUG0OUBbJrW8R03OgiyqZCnUTY0e8xp4kXUyWnxbQOmECsUVuxcoaHUzbYj

