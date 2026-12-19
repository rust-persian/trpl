// ساید منوی فصل‌ها.
// - روی صفحه‌ی عریض: فصل فعلی را در منو به وسط می‌آورد.
// - روی صفحه‌ی باریک: یک دکمه‌ی «فهرست» در هدر می‌سازد که منو را
//   به‌شکل کشو باز و بسته می‌کند (نمایشش با CSS است، نه اینجا).
// فقط خود منو اسکرول می‌شود، نه کل صفحه (scrollIntoView این‌کار را نمی‌کند).
//
// همه‌چیز داخل یک تابع است تا متغیرها (مثل header) با اسکریپت‌های دیگر
// تداخل نکنند؛ اسکریپت‌های معمولی یک scope سراسری مشترک دارند.

(() => {
    const toc = document.querySelector(".toc");
    const header = document.querySelector(".site-header .container");

    function centerCurrent() {
        const current = toc ? toc.querySelector(".current") : null;

        if (!toc || !current) return;

        toc.scrollTop =
            current.offsetTop - toc.clientHeight / 2 + current.offsetHeight / 2;
    }

    if (!toc) return;

    centerCurrent();

    if (!header) return;

    toc.id = "toc";

    const button = document.createElement("button");
    button.type = "button";
    button.className = "toc-toggle";
    button.setAttribute("aria-controls", "toc");

    // لایه‌ی تیره‌ی پشت کشو؛ لمسش کشو را می‌بندد.
    const backdrop = document.createElement("div");
    backdrop.className = "toc-backdrop";

    const setOpen = (open) => {
        document.body.classList.toggle("toc-open", open);
        button.textContent = open ? "بستن" : "فهرست";
        button.setAttribute("aria-expanded", String(open));

        if (open) {
            // کشو زیر هدر شروع می‌شود؛ ارتفاع هدر را همین‌جا می‌خوانیم.
            const top = header.parentElement.offsetHeight;

            document.documentElement.style.setProperty("--header-h", `${top}px`);
            centerCurrent();
        }
    };

    setOpen(false);

    button.addEventListener("click", () => {
        setOpen(!document.body.classList.contains("toc-open"));
    });

    backdrop.addEventListener("click", () => setOpen(false));

    document.addEventListener("keydown", (event) => {
        if (event.key === "Escape") setOpen(false);
    });

    // برگشتن با دکمه‌ی Back ممکن است صفحه را با کشوی باز برگرداند.
    window.addEventListener("pageshow", () => setOpen(false));

    header.appendChild(button);
    document.body.appendChild(backdrop);
})();
