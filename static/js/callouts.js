// نقل‌قول‌هایی که با «Note:»، «Warning:» و مانند آن شروع می‌شوند را به کادر تبدیل می‌کند.
const KINDS = {
    note: "info",
    "نکته": "info",
    warning: "warning",
    "هشدار": "warning",
    caution: "danger",
    important: "danger",
    "احتیاط": "danger",
    "مهم": "danger",
};

// root: کل صفحه یا فقط یک بخش (پیش‌نمایش پروژه بعد از هر به‌روزرسانی).
function applyCallouts(root = document) {
    root.querySelectorAll(".prose-content blockquote").forEach((quote) => {
        const text = quote.textContent.trim();
        const match = text.match(/^([^\s:：]+)\s*[:：]/);
        if (!match) return;

        const kind = KINDS[match[1].toLowerCase()];
        if (!kind) return;

        quote.classList.add("callout", `callout-${kind}`);
    });
}

window.applyCallouts = applyCallouts;

applyCallouts();
