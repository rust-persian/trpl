// دو پنل کناری:
// - .toc      فهرست فصل‌ها (سمت راست)
// - .outline  عنوان‌های همین صفحه (سمت چپ)
// روی صفحه‌ی عریض هر دو ثابت‌اند. روی صفحه‌ی باریک برای هر کدام یک دکمه
// در هدر ساخته می‌شود که آن را به‌شکل کشو باز و بسته می‌کند
// (اینکه کشو از کدام سمت و در چه عرضی باشد، کار CSS است).
//
// همه‌چیز داخل یک تابع است تا متغیرها (مثل header) با اسکریپت‌های دیگر
// تداخل نکنند؛ اسکریپت‌های معمولی یک scope سراسری مشترک دارند.

(() => {
    const header = document.querySelector(".site-header .container");
    // تابع «ببند» همه‌ی کشوها؛ دو کشو هم‌زمان باز نمی‌مانند.
    const closers = [];

    // خط فعلی را وسط پنل می‌آورد. فقط خود پنل اسکرول می‌شود، نه کل صفحه
    // (scrollIntoView این‌کار را نمی‌کند).
    function centerCurrent(panel) {
        // خودِ لینک، نه li: در درخت عناوین، li زیرعنوان‌ها را هم در بر دارد.
        const current = panel.querySelector(".current > a");

        if (!current) return;

        // فاصله‌ی لینک تا بالای پنل (offsetTop در درخت تو در تو درست نیست).
        const offset =
            current.getBoundingClientRect().top - panel.getBoundingClientRect().top;

        panel.scrollTop += offset - panel.clientHeight / 2 + current.offsetHeight / 2;
    }

    // name هم id پنل است و هم اول نام کلاس‌ها: toc-toggle، toc-open، …
    function createDrawer(name, label) {
        const panel = document.querySelector(`.${name}`);

        if (!panel) return;

        centerCurrent(panel);

        if (!header) return;

        panel.id = name;

        const button = document.createElement("button");
        button.type = "button";
        button.className = `${name}-toggle`;
        button.setAttribute("aria-controls", name);

        // لایه‌ی تیره‌ی پشت کشو؛ لمسش کشو را می‌بندد.
        const backdrop = document.createElement("div");
        backdrop.className = `${name}-backdrop`;

        const setOpen = (open) => {
            document.body.classList.toggle(`${name}-open`, open);
            button.textContent = open ? "بستن" : label;
            button.setAttribute("aria-expanded", String(open));

            if (open) {
                // کشو زیر هدر شروع می‌شود؛ ارتفاع هدر را همین‌جا می‌خوانیم.
                const top = header.parentElement.offsetHeight;

                document.documentElement.style.setProperty("--header-h", `${top}px`);
                centerCurrent(panel);
            }
        };

        setOpen(false);
        closers.push(() => setOpen(false));

        button.addEventListener("click", () => {
            const open = !document.body.classList.contains(`${name}-open`);

            closers.forEach((close) => close());
            setOpen(open);
        });

        backdrop.addEventListener("click", () => setOpen(false));

        // بعد از انتخاب یک خط، کشو بسته می‌شود و مرورگر به مقصد می‌رود.
        panel.addEventListener("click", (event) => {
            if (event.target.closest("a")) setOpen(false);
        });

        header.appendChild(button);
        document.body.appendChild(backdrop);
    }

    createDrawer("toc", "فهرست");
    createDrawer("outline", "عناوین");

    const closeAll = () => closers.forEach((close) => close());

    document.addEventListener("keydown", (event) => {
        if (event.key === "Escape") closeAll();
    });

    // برگشتن با دکمه‌ی Back ممکن است صفحه را با کشوی باز برگرداند.
    window.addEventListener("pageshow", closeAll);
})();
