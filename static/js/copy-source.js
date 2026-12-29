// دکمه‌هایی که data-copy-target دارند، متن عنصر هدف را در کلیپ‌بورد می‌گذارند.

async function copyText(text) {
    try {
        await navigator.clipboard.writeText(text);
        return true;
    } catch {
        // اگر Clipboard API در دسترس نبود (مثلاً صفحه‌ی غیر امن)، روش قدیمی.
    }

    const area = document.createElement("textarea");
    area.value = text;
    area.style.position = "fixed";
    area.style.opacity = "0";
    // داخل پنجره‌ی modal، عنصرهای بیرون از آن انتخاب‌پذیر نیستند.
    (document.querySelector("dialog[open]") ?? document.body).appendChild(area);
    area.select();

    let ok;
    try {
        ok = document.execCommand("copy");
    } catch {
        ok = false;
    }

    area.remove();
    return ok;
}

// یک listener برای کل صفحه: دکمه‌ای که بعداً اضافه شود (پنجره‌ی ترجمه) هم کار می‌کند.
document.addEventListener("click", async (event) => {
    const button = event.target instanceof Element
        ? event.target.closest("[data-copy-target]")
        : null;
    if (!button) return;

    const target = document.getElementById(button.dataset.copyTarget);
    if (!target) return;

    const label = button.querySelector(".copy-label");
    // متن اصلی برچسب یک بار نگه داشته می‌شود تا کلیک پشت سر هم خرابش نکند.
    if (label) label.dataset.original ??= label.textContent;

    const ok = await copyText(target.textContent);

    if (!label) return;

    label.textContent = ok ? "کپی شد ✓" : "خطا در کپی";
    setTimeout(() => {
        label.textContent = label.dataset.original;
    }, 1500);
});
