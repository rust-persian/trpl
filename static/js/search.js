// ۱) پنجره‌ی جستجو: روی همان صفحه باز می‌شود (دکمه‌ی هدر، «/» یا Ctrl+K)
//    و نتیجه‌ها هم‌زمان با تایپ می‌آیند.
// ۲) وقتی به نتیجه‌ای می‌رویم، بلوک مقصد چند ثانیه کادر می‌گیرد و کلمه‌ها
//    رنگی می‌شوند، بعد محو می‌شوند.
//
// همه‌چیز داخل یک تابع است تا نام‌ها با اسکریپت‌های دیگر تداخل نکنند.

(() => {
    // همان قانون‌های fold_char در crates/core/src/search.rs.
    const SKIPPED = /[\u200c\u200d\u0640\u064b-\u065f\u0670]/;
    const SAME = {
        "ي": "ی", "ى": "ی", "ئ": "ی", "ك": "ک", "أ": "ا", "إ": "ا", "آ": "ا",
        "ؤ": "و", "ة": "ه", "ۀ": "ه", "‘": "'", "’": "'", "“": '"', "”": '"',
    };

    function foldChar(c) {
        if (SKIPPED.test(c)) return "";
        if (/\s/.test(c)) return " ";

        const code = c.charCodeAt(0);
        if (code >= 0x06f0 && code <= 0x06f9) return String(code - 0x06f0);
        if (code >= 0x0660 && code <= 0x0669) return String(code - 0x0660);

        return SAME[c] ?? c.toLowerCase();
    }

    // متن بلوک را «تا» می‌کند و برای هر حرف به یاد می‌سپارد کجای صفحه بوده.
    // متن یک بلوک ممکن است بین چند گره پخش باشد (مثلاً کد رنگی‌شده).
    function foldElement(element) {
        const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT, {
            acceptNode: (node) =>
                // دکمه‌ها و برچسب‌ها جزو متن کتاب نیستند.
                node.parentElement.closest(".code-tools, .block-actions, .badge, summary, button")
                    ? NodeFilter.FILTER_REJECT
                    : NodeFilter.FILTER_ACCEPT,
        });
        let text = "";
        const places = [];

        for (let node = walker.nextNode(); node; node = walker.nextNode()) {
            for (let i = 0; i < node.data.length; i++) {
                const folded = foldChar(node.data[i]);

                if (!folded || (folded === " " && (text === "" || text.endsWith(" ")))) continue;

                for (const piece of folded) {
                    text += piece;
                    places.push({ node, offset: i });
                }
            }
        }

        return { text, places };
    }

    function findRanges(element, query) {
        const phrase = [...query].map(foldChar).join("").replace(/ +/g, " ").trim();
        const { text, places } = foldElement(element);
        // اول کل عبارت؛ اگر نبود تک‌تک کلمه‌ها.
        const needles = text.includes(phrase)
            ? [phrase]
            : phrase.split(" ").filter((word) => word.length >= 2);
        const ranges = [];

        for (const needle of needles) {
            if (!needle) continue;

            for (let at = text.indexOf(needle); at !== -1; at = text.indexOf(needle, at + needle.length)) {
                const first = places[at];
                const last = places[at + needle.length - 1];
                const range = new Range();

                range.setStart(first.node, first.offset);
                range.setEnd(last.node, last.offset + 1);
                ranges.push(range);
            }
        }

        return ranges;
    }

    // کادر و رنگ بعد از این مدت (میلی‌ثانیه) برداشته می‌شوند.
    const MARK_TIME = 3000;
    let markTimer = 0;

    function clearMark() {
        clearTimeout(markTimer);
        document.querySelector(".search-target")?.classList.remove("search-target");
        window.CSS?.highlights?.delete("search");
    }

    // کلمه را از آدرس برمی‌داریم تا با تازه کردن صفحه دوباره رنگی نشود.
    function forgetQuery() {
        const url = new URL(location.href);

        url.searchParams.delete("q");
        history.replaceState(history.state, "", url);
    }

    function showMatch() {
        const query = new URLSearchParams(location.search).get("q");
        const id = decodeURIComponent(location.hash.slice(1));

        if (!query || !id) return;

        const block = document.getElementById(id);

        if (!block) return;

        clearMark();
        forgetQuery();
        block.classList.add("search-target");
        markTimer = setTimeout(clearMark, MARK_TIME);

        // کد پروژه‌ها عمداً بسته است؛ بازش نمی‌کنیم.
        if (block.querySelector("details, .project-code") || block.matches("details")) {
            block.scrollIntoView({ block: "center" });
            return;
        }

        const ranges = findRanges(block, query);

        // اگر کلمه در خط پنهان کد است، خط‌ها را نشان بده (دکمه‌ی چشم).
        if (ranges.some((range) => range.startContainer.parentElement.closest(".boring"))) {
            block.querySelector(".code-eye")?.click();
        }

        // مرورگرهای قدیمی فقط کادر دور بلوک را می‌بینند.
        if (window.Highlight && CSS.highlights) {
            CSS.highlights.set("search", new Highlight(...ranges));
        }

        // بلوک بلندتر از صفحه باید از بالا دیده شود، نه از وسط.
        const fits = block.offsetHeight < window.innerHeight * 0.6;

        block.scrollIntoView({ block: fits ? "center" : "start" });
    }

    // ---------- پنجره‌ی جستجو ----------
    const dialog = document.getElementById("search-dialog");

    // مرورگر خیلی قدیمی: دکمه‌ی جستجو پنهان می‌ماند.
    if (dialog?.showModal) {
        setupDialog(dialog);
    }

    function setupDialog(dialog) {
        const form = dialog.querySelector("form");
        const input = form.querySelector("input[type=search]");
        const body = dialog.querySelector(".search-dialog-body");
        // صبر می‌کنیم تا تایپ کمی مکث کند؛ برای هر حرف درخواست نمی‌دهیم.
        const WAIT = 200;
        let timer = 0;
        let request = null;
        let selected = -1;

        const hits = () => [...body.querySelectorAll("a.search-hit")];

        function open() {
            // پنجره‌ی دیگری (مثلاً فرم ترجمه) باز است؛ رویش نمی‌رویم.
            if (document.querySelector("dialog[open]")) return;

            dialog.showModal();
            document.documentElement.classList.add("search-open");
            input.select();
        }

        dialog.addEventListener("close", () => {
            document.documentElement.classList.remove("search-open");
        });

        function select(index) {
            const list = hits();

            if (!list.length) return;

            selected = (index + list.length) % list.length;
            list.forEach((hit, i) => hit.classList.toggle("is-selected", i === selected));
            list[selected].scrollIntoView({ block: "nearest" });
        }

        function message(text) {
            const p = document.createElement("p");

            p.className = "meta";
            p.textContent = text;
            body.replaceChildren(p);
        }

        async function search() {
            // جواب درخواست قبلی دیگر به کار نمی‌آید.
            request?.abort();
            selected = -1;

            if (input.value.trim().length < 2) {
                message(body.dataset.hint);
                return;
            }

            request = new AbortController();

            try {
                const params = new URLSearchParams(new FormData(form));
                const response = await fetch(`/search?${params}`, {
                    headers: { "x-requested-with": "fetch" },
                    signal: request.signal,
                });

                if (!response.ok) {
                    message(
                        response.status === 429
                            ? "درخواست‌ها زیاد شد؛ کمی بعد دوباره تلاش کنید."
                            : "جستجو انجام نشد. دوباره تلاش کنید.",
                    );
                    return;
                }

                // HTML را خود سرور ساخته و متن‌ها در آن escape شده‌اند.
                body.innerHTML = await response.text();
                body.scrollTop = 0;
                select(0);
            } catch (error) {
                if (error.name !== "AbortError") {
                    message("ارتباط با سرور برقرار نشد.");
                }
            }
        }

        input.addEventListener("input", () => {
            clearTimeout(timer);
            timer = setTimeout(search, WAIT);
        });

        form.addEventListener("change", (event) => {
            if (event.target.name === "in") search();
        });

        // Enter نتیجه‌ی انتخاب‌شده را باز می‌کند و فرم فرستاده نمی‌شود.
        form.addEventListener("submit", (event) => {
            event.preventDefault();

            const hit = hits()[selected];

            if (hit) {
                hit.click();
            } else {
                clearTimeout(timer);
                search();
            }
        });

        input.addEventListener("keydown", (event) => {
            // در کادر جستجو، مرورگر با Esc اول متن را پاک می‌کند؛
            // ما می‌خواهیم همان بار اول پنجره بسته شود.
            if (event.key === "Escape") {
                event.preventDefault();
                dialog.close();
            } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
                event.preventDefault();
                select(selected + (event.key === "ArrowDown" ? 1 : -1));
            }
        });

        dialog.addEventListener("click", (event) => {
            // کلیک روی پس‌زمینه‌ی تیره (خود dialog) یا دکمه‌ی Esc.
            if (event.target === dialog || event.target.closest(".search-close")) {
                dialog.close();
                return;
            }

            const hit = event.target.closest("a.search-hit");

            // Ctrl+کلیک و مانند آن: مرورگر در تب تازه باز کند.
            if (!hit || event.ctrlKey || event.metaKey || event.shiftKey) return;

            dialog.close();

            const url = new URL(hit.href);
            const samePage =
                url.pathname === location.pathname &&
                url.searchParams.get("page") === new URLSearchParams(location.search).get("page");

            // نتیجه در همین صفحه است: بدون بارگذاری دوباره به آن می‌رویم.
            if (samePage && url.hash) {
                event.preventDefault();
                history.pushState(null, "", url);
                showMatch();
            }
        });

        // دکمه‌ی «جستجو» در هدر.
        const button = document.querySelector(".site-header .search-button");

        if (button) {
            button.hidden = false;
            button.addEventListener("click", open);
        }

        document.addEventListener("keydown", (event) => {
            // event.code: در چیدمان فارسی صفحه‌کلید هم Ctrl+K کار کند.
            const ctrlK = (event.ctrlKey || event.metaKey) && event.code === "KeyK";
            const typing = event.target.closest?.("input, textarea, select, [contenteditable]");
            const slash = event.key === "/" && !event.ctrlKey && !event.metaKey && !event.altKey && !typing;

            if ((!ctrlK && !slash) || event.defaultPrevented) return;

            event.preventDefault();
            open();
        });
    }

    showMatch();
})();
