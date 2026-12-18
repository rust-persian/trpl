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

    const behavior = () => (reducedMotion.matches ? "auto" : "smooth");

    function update() {
        const maxScroll =
            document.documentElement.scrollHeight - window.innerHeight;
        const y = window.scrollY;
        const isLong = maxScroll > MIN_SCROLLABLE;

        topButton.hidden = !(isLong && y > EDGE_GAP);
        bottomButton.hidden = !(isLong && maxScroll - y > EDGE_GAP);
    }

    topButton.addEventListener("click", () => {
        window.scrollTo({ top: 0, behavior: behavior() });
    });

    bottomButton.addEventListener("click", () => {
        window.scrollTo({
            top: document.documentElement.scrollHeight,
            behavior: behavior(),
        });
    });

    window.addEventListener("scroll", update, { passive: true });
    window.addEventListener("resize", update);

    // تصویرها و بلوک‌های کد با تأخیر بارگذاری می‌شوند و ارتفاع صفحه عوض می‌شود.
    if ("ResizeObserver" in window) {
        new ResizeObserver(update).observe(document.body);
    }

    update();
}
