const STORAGE_KEY = "edit-mode";

function readSaved() {
    try {
        return localStorage.getItem(STORAGE_KEY) === "1";
    } catch {
        return false;
    }
}

function save(on) {
    try {
        localStorage.setItem(STORAGE_KEY, on ? "1" : "0");
    } catch {
        // حالت خصوصی مرورگر: ذخیره نشود، ولی برنامه کار می‌کند.
    }
}

// روشن و خاموش شدن حالت ویرایش، نوار دکمه‌ها را بین بلوک‌ها اضافه و کم می‌کند.
// اولین بلوکی که دیده می‌شود سر جایش نگه داشته می‌شود تا متن نپرد.
function keepReadingPlace(change) {
    const root = document.documentElement;
    const header = document.querySelector(".site-header")?.offsetHeight ?? 0;
    const anchor = [...document.querySelectorAll(".prose-content > *")].find(
        (block) => block.getBoundingClientRect().bottom > header,
    );

    if (!anchor || window.scrollY === 0) {
        change();
        return;
    }

    const before = anchor.getBoundingClientRect().top;

    // مرورگر خودش هم‌زمان اسکرول را جابه‌جا نکند.
    root.style.overflowAnchor = "none";
    change();
    window.scrollBy({
        top: anchor.getBoundingClientRect().top - before,
        behavior: "instant",
    });
    requestAnimationFrame(() => root.style.removeProperty("overflow-anchor"));
}

// دکمه وقتی ساخته می‌شود که صفحه دکمه‌ی ترجمه داشته باشد. block-actions.js بعد از
// ثبت اولین ترجمه‌ی صفحه دوباره این تابع را صدا می‌زند.
function ensureEditToggle() {
    const header = document.querySelector(".site-header .container");
    const hasActions = document.querySelector(".prose-content .block-actions");

    if (!header || !hasActions || header.querySelector(".edit-toggle")) return;

    const button = document.createElement("button");
    button.type = "button";
    button.className = "edit-toggle";

    const apply = (on) => {
        document.body.classList.toggle("edit-mode", on);
        button.textContent = on ? "پایان ویرایش" : "ویرایش";
        button.setAttribute("aria-pressed", String(on));
    };

    apply(readSaved());

    button.addEventListener("click", () => {
        const on = !document.body.classList.contains("edit-mode");

        keepReadingPlace(() => apply(on));
        save(on);
    });

    header.appendChild(button);
}

window.ensureEditToggle = ensureEditToggle;

ensureEditToggle();
