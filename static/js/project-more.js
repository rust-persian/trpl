// دکمه‌ی «+N» روی چیپ‌های پیش‌نیاز، crate و مشارکت‌کنندگان:
// پنجره‌ی <dialog> کنار دکمه را در وسط صفحه باز می‌کند.
// بستن: دکمه‌ی «بستن»، کلید Escape (خود مرورگر) یا کلیک روی پس‌زمینه.
//
// همه‌چیز داخل یک تابع است تا متغیرها با اسکریپت‌های دیگر تداخل نکنند.

(() => {
    document.querySelectorAll("[data-more-open]").forEach((button) => {
        // دکمه و پنجره‌اش داخل یک گروه هستند.
        const group = button.closest(".project-prereqs, .contributors");
        const dialog = group ? group.querySelector("dialog.more-dialog") : null;

        if (!dialog) return;

        button.addEventListener("click", () => {
            if (!dialog.open) {
                dialog.showModal();
                // صفحه‌ی پشت پنجره اسکرول نشود (projects.css).
                document.body.classList.add("dialog-open");
            }
        });
    });

    document.querySelectorAll("dialog.more-dialog").forEach((dialog) => {
        // با هر راهی که بسته شود (دکمه، Escape یا پس‌زمینه).
        dialog.addEventListener("close", () => {
            document.body.classList.remove("dialog-open");
        });

        // کلیک روی پس‌زمینه‌ی تیره: target خود dialog است
        // (محتوا داخل .more-dialog-inner است و padding خود dialog صفر است).
        dialog.addEventListener("click", (event) => {
            if (event.target === dialog) dialog.close();
        });
    });
})();
