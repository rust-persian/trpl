// ۱) لینک‌های خارجی در تب جدید و به‌شکل ایمن باز می‌شوند.
// ۲) لینک‌های داخلی در همین تب باز می‌شوند، ولی صفحه‌ی مقصد از قبل
//    (با hover، لمس یا دیده‌شدن) پیش‌بارگذاری می‌شود تا باز شدنش سریع باشد.

// آدرس‌هایی که قبلاً prefetch کرده‌ایم؛ یک آدرس دو بار درخواست نمی‌شود.
const prefetched = new Set();

function parseUrl(link) {
    try {
        return new URL(link.href, location.href);
    } catch {
        return null;
    }
}

function isWebUrl(url) {
    return url.protocol === "http:" || url.protocol === "https:";
}

// ---------- لینک‌های خارجی ----------

function markExternal(link) {
    link.target = "_blank";

    // rel قبلی (مثلاً چیزی که ammonia گذاشته) حفظ می‌شود و دو مقدار ایمنی اضافه می‌شود.
    const rel = new Set(
        (link.getAttribute("rel") ?? "").split(/\s+/).filter(Boolean),
    );

    rel.add("noopener");
    rel.add("noreferrer");
    link.setAttribute("rel", [...rel].join(" "));
}

// root: کل صفحه یا فقط بلوکی که تازه جایگزین شده (block-actions.js).
function markExternalLinks(root = document) {
    root.querySelectorAll("a[href]").forEach((link) => {
        const url = parseUrl(link);

        // mailto:، tel:، لینک‌های #بخش و لینک‌های داخلی دست نمی‌خورند.
        if (url && isWebUrl(url) && url.origin !== location.origin) {
            markExternal(link);
        }
    });
}

window.markExternalLinks = markExternalLinks;

markExternalLinks();

// ---------- پیش‌بارگذاری لینک‌های داخلی ----------

// کاربری که صرفه‌جویی در داده یا اینترنت خیلی کند دارد، prefetch نمی‌گیرد.
function canPrefetch() {
    const connection = navigator.connection;

    if (!connection) return true;

    return !connection.saveData && !/(^|-)2g$/.test(connection.effectiveType ?? "");
}

// فقط صفحه‌ی اصلی و صفحه‌های فصل. صفحه‌های مدیریت و فرم‌ها نه.
function isPrefetchable(link, url) {
    if (!url || !isWebUrl(url) || url.origin !== location.origin) return false;
    if (link.hasAttribute("download")) return false;
    if (link.target && link.target !== "_self") return false;

    // همین صفحه (مثلاً لینک #بخش) نیازی به prefetch ندارد.
    if (url.pathname === location.pathname && url.search === location.search) {
        return false;
    }

    return (
        url.pathname === "/" ||
        (url.pathname.startsWith("/book/") && url.pathname.endsWith(".html"))
    );
}

function prefetch(link) {
    const url = parseUrl(link);

    if (!isPrefetchable(link, url) || !canPrefetch()) return;

    const key = url.pathname + url.search;

    if (prefetched.has(key)) return;
    prefetched.add(key);

    const hint = document.createElement("link");

    hint.rel = "prefetch";
    hint.href = key;
    document.head.appendChild(hint);
}

function linkFrom(event) {
    return event.target instanceof Element ? event.target.closest("a[href]") : null;
}

// ماوس روی لینک می‌رود.
document.addEventListener("pointerover", (event) => {
    const link = linkFrom(event);

    if (link) prefetch(link);
});

// لمس یا فشردن لینک (موبایل). قبل از رها شدن انگشت شروع می‌شود.
document.addEventListener(
    "pointerdown",
    (event) => {
        const link = linkFrom(event);

        if (link) prefetch(link);
    },
    { passive: true },
);

// دکمه‌های «قبلی» و «بعدی» پایین فصل: به‌محض دیده‌شدن prefetch می‌شوند.
if ("IntersectionObserver" in window) {
    const observer = new IntersectionObserver((entries) => {
        for (const entry of entries) {
            if (entry.isIntersecting) {
                prefetch(entry.target);
                observer.unobserve(entry.target);
            }
        }
    });

    document.querySelectorAll(".pager a").forEach((link) => observer.observe(link));
}
