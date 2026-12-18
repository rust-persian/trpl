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
    document.body.appendChild(area);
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

document.querySelectorAll("[data-copy-target]").forEach((button) => {
    const label = button.querySelector(".copy-label");
    const original = label ? label.textContent : "";

    button.addEventListener("click", async () => {
        const target = document.getElementById(button.dataset.copyTarget);
        if (!target) return;

        const ok = await copyText(target.textContent);

        if (label) {
            label.textContent = ok ? "کپی شد ✓" : "خطا در کپی";
        }

        setTimeout(() => {
            if (label) label.textContent = original;
        }, 1500);
    });
});
