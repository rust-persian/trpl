// پنل «در این صفحه»: هنگام اسکرول، عنوانی که در حال خواندنش هستیم
// در پنل هایلایت می‌شود. (باز و بسته شدن کشو در toc.js است.)
//
// همه‌چیز داخل یک تابع است تا متغیرها با اسکریپت‌های دیگر تداخل نکنند.

(() => {
    const panel = document.querySelector(".outline");

    if (!panel) return;

    // فقط لینک‌های همین صفحه؛ عنوان‌های صفحه‌های دیگرِ پروژه هایلایت نمی‌شوند.
    const items = [];

    panel.querySelectorAll('a[href^="#"]').forEach((link) => {
        const id = link.getAttribute("href").slice(1);

        // عنصر هر بار از نو پیدا می‌شود، چون ویرایش درجا ممکن است عوضش کرده باشد.
        if (document.getElementById(id)) {
            items.push({
                link,
                get target() {
                    return document.getElementById(id);
                },
            });
        }
    });

    if (items.length === 0) return;

    const header = document.querySelector(".site-header");
    let active = null;
    let scheduled = false;

    // آخرین عنوانی که از زیر هدر رد شده، همان بخشِ در حال خواندن است.
    function findCurrent() {
        const page = document.documentElement;

        // ته صفحه: عنوان‌های آخر هیچ‌وقت به بالای صفحه نمی‌رسند.
        if (window.innerHeight + window.scrollY >= page.scrollHeight - 2) {
            return items[items.length - 1];
        }

        // ۴۰ پیکسل زیر هدر؛ کمی پایین‌تر از جایی که کلیک، عنوان را می‌گذارد.
        const line = (header ? header.offsetHeight : 0) + 40;
        let current = items[0];

        for (const item of items) {
            if (item.target.getBoundingClientRect().top > line) break;
            current = item;
        }

        return current;
    }

    // اگر خط هایلایت‌شده از دید پنل بیرون است، فقط خود پنل اسکرول می‌شود.
    function keepVisible(link) {
        const box = panel.getBoundingClientRect();
        const line = link.getBoundingClientRect();

        if (line.top < box.top) {
            panel.scrollTop -= box.top - line.top + 8;
        } else if (line.bottom > box.bottom) {
            panel.scrollTop += line.bottom - box.bottom + 8;
        }
    }

    // عنوان‌های بالادستِ یک خط در درخت کلاس on-path می‌گیرند (یا پس می‌دهند).
    function markPath(link, on) {
        let item = link.parentElement.parentElement.closest("li");

        while (item) {
            item.classList.toggle("on-path", on);
            item = item.parentElement.closest("li");
        }
    }

    function update() {
        scheduled = false;

        const current = findCurrent();

        if (current === active) return;

        if (active) {
            active.link.removeAttribute("aria-current");
            active.link.parentElement.classList.remove("current");
            markPath(active.link, false);
        }

        active = current;
        active.link.setAttribute("aria-current", "location");
        active.link.parentElement.classList.add("current");
        markPath(active.link, true);
        keepVisible(active.link);
    }

    // رویداد scroll ده‌ها بار در ثانیه می‌آید؛ در هر فریم فقط یک بار حساب می‌کنیم.
    function schedule() {
        if (scheduled) return;

        scheduled = true;
        requestAnimationFrame(update);
    }

    window.addEventListener("scroll", schedule, { passive: true });
    window.addEventListener("resize", schedule);
    window.addEventListener("load", schedule);

    update();
})();
