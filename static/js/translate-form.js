// فرم ثبت / ویرایش ترجمه:
// - Ctrl + Enter (یا ⌘ + Enter) فرم را ذخیره می‌کند.
// - بعد از کلیک روی ذخیره، دکمه غیرفعال می‌شود تا دوبار ثبت نشود.
// - اگر متن عوض شده و ذخیره نشده، مرورگر قبل از خروج هشدار می‌دهد.
//
// فرم پروژه‌ها (project-form) را project-form.js اداره می‌کند.
//
// همه‌چیز داخل یک تابع است تا متغیرها با اسکریپت‌های دیگر تداخل نکنند.

(() => {
    const form = document.querySelector(".translate-form");
    if (!form) return;

    // فرم پروژه بدون رفرش ذخیره می‌شود و کارش با project-form.js است.
    if (form.classList.contains("project-form")) return;

    const box = form.querySelector(".translate-box");
    const button = form.querySelector('button[type="submit"]');
    if (!box || !button) return;

    const originalLabel = button.textContent;
    // متن اولیه‌ی کادر (در حالت ویرایش یا پیش‌نویس پر است).
    const initialValue = box.value;
    let submitting = false;

    box.addEventListener("keydown", (event) => {
        const isSave = (event.ctrlKey || event.metaKey) && event.key === "Enter";

        if (isSave) {
            event.preventDefault();
            form.requestSubmit(button);
        }
    });

    form.addEventListener("submit", () => {
        submitting = true;
        button.disabled = true;
        button.textContent = "در حال ذخیره…";
    });

    window.addEventListener("beforeunload", (event) => {
        if (!submitting && box.value !== initialValue) {
            event.preventDefault();
            event.returnValue = "";
        }
    });

    // برگشتن با دکمه‌ی Back ممکن است صفحه را با دکمه‌ی غیرفعال برگرداند.
    window.addEventListener("pageshow", () => {
        submitting = false;
        button.disabled = false;
        button.textContent = originalLabel;
    });
})();
