// تم روشن/تاریک.
//
// این فایل در <head> و بدون defer بارگذاری می‌شود تا تم پیش از اولین رسم
// صفحه اعمال شود (وگرنه در تم تیره صفحه یک لحظه سفید می‌شود).
//
// قاعده: تا وقتی کاربر دکمه را نزده، تم سیستم دنبال می‌شود؛ بعد از آن
// انتخاب خودش در localStorage می‌ماند.

(() => {
    const STORAGE_KEY = "theme";
    // هم‌رنگ --background در app.css (رنگ نوار مرورگر گوشی)
    const BROWSER_COLORS = { light: "#faf8f4", dark: "#17191e" };

    const root = document.documentElement;
    const systemDark = window.matchMedia("(prefers-color-scheme: dark)");

    function readSaved() {
        try {
            const value = localStorage.getItem(STORAGE_KEY);

            return value === "light" || value === "dark" ? value : null;
        } catch {
            return null;
        }
    }

    function save(theme) {
        try {
            localStorage.setItem(STORAGE_KEY, theme);
        } catch {
            // حالت خصوصی مرورگر: ذخیره نشود، ولی دکمه کار می‌کند.
        }
    }

    const preferred = () => readSaved() ?? (systemDark.matches ? "dark" : "light");

    // متن دکمه می‌گوید با زدنش چه می‌شود.
    function updateButton() {
        const button = document.querySelector(".theme-toggle");

        if (!button) return;

        const label =
            root.dataset.theme === "dark" ? "رفتن به تم روشن" : "رفتن به تم تاریک";

        button.title = label;
        button.setAttribute("aria-label", label);
    }

    function apply(theme) {
        root.dataset.theme = theme;

        document.querySelectorAll('meta[name="theme-color"]').forEach((meta) => {
            meta.content = BROWSER_COLORS[theme];
        });

        updateButton();
    }

    apply(preferred());

    // دکمه هنوز ساخته نشده، پس کلیک را روی document می‌شنویم.
    document.addEventListener("click", (event) => {
        if (!event.target.closest(".theme-toggle")) return;

        const next = root.dataset.theme === "dark" ? "light" : "dark";

        apply(next);
        save(next);
    });

    document.addEventListener("DOMContentLoaded", updateButton);

    // تغییر تم سیستم (فقط اگر کاربر خودش انتخابی نکرده باشد اثر دارد)
    systemDark.addEventListener("change", () => apply(preferred()));

    // تغییر تم در یک زبانه‌ی دیگر
    window.addEventListener("storage", (event) => {
        if (event.key === STORAGE_KEY) apply(preferred());
    });

    // برگشتن با دکمه‌ی Back صفحه را از حافظه برمی‌گرداند؛ تم را تازه کن.
    window.addEventListener("pageshow", () => apply(preferred()));
})();
