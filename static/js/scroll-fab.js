// دکمه‌های شناور «بالای صفحه» و «پایین صفحه».
// فقط در صفحه‌های بلند و فقط وقتی جایی برای رفتن هست دیده می‌شوند.

const topButton = document.getElementById("fab-top");
const bottomButton = document.getElementById("fab-bottom");

if (topButton && bottomButton) {
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");

    // صفحه‌هایی که کمتر از این مقدار اسکرول دارند، دکمه نمی‌گیرند.
    const MIN_SCROLLABLE = 600;
    // فاصله‌ای که بعد از آن دکمه‌ی مربوط دیده می‌شود.
    const EDGE_GAP = 300;

    // فاصله‌ی بیشتر از این تعداد «صفحه‌ی نمایش» بدون انیمیشن طی می‌شود.
    // انیمیشن روی مسیر خیلی بلند کند است و ممکن است نیمه‌کاره بماند.
    const SMOOTH_SCREENS = 3;

    function goTo(top) {
        const distance = Math.abs(top - window.scrollY);
        const isFar = distance > window.innerHeight * SMOOTH_SCREENS;
        const behavior = isFar || reducedMotion.matches ? "instant" : "smooth";

        window.scrollTo({ top, behavior });
    }

    function update() {
        const maxScroll =
            document.documentElement.scrollHeight - window.innerHeight;
        const y = window.scrollY;
        const isLong = maxScroll > MIN_SCROLLABLE;

        topButton.hidden = !(isLong && y > EDGE_GAP);
        bottomButton.hidden = !(isLong && maxScroll - y > EDGE_GAP);
    }

    topButton.addEventListener("click", () => {
        goTo(0);
    });

    bottomButton.addEventListener("click", () => {
        goTo(document.documentElement.scrollHeight - window.innerHeight);
    });

    window.addEventListener("scroll", update, { passive: true });
    window.addEventListener("resize", update);

    // تصویرها و بلوک‌های کد با تأخیر بارگذاری می‌شوند و ارتفاع صفحه عوض می‌شود.
    if ("ResizeObserver" in window) {
        new ResizeObserver(update).observe(document.body);
    }

    update();
}
