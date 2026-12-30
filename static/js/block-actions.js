// دکمه‌های ترجمه (تأیید بازبینی، حذف، افزودن و ویرایش) و پیشنهاد مشارکت‌کننده،
// بدون بارگذاری دوباره‌ی صفحه.
//
// سرور همان است که بود: هر فرم را با fetch می‌فرستیم، fetch خودش redirect را دنبال
// می‌کند و HTML صفحه‌ی به‌روزشده را برمی‌گرداند. از آن HTML فقط همان بلوکی را که
// عوض شده برمی‌داریم و جای بلوک قبلی می‌گذاریم؛ پس اسکرول تکان نمی‌خورد.
//
// اگر JavaScript خاموش باشد، فرم‌ها و لینک‌ها مثل قبل کار می‌کنند.
//
// همه‌چیز داخل یک تابع است تا متغیرها با اسکریپت‌های دیگر تداخل نکنند.

(() => {
    const STATUS_PATH = "/book/translate/status";
    const DELETE_PATH = "/book/translate/delete";
    const DRAFT_REVIEW_PATH = "/admin/drafts/review";
    const DRAFTS_PATH = "/admin/drafts";
    // فرم پیشنهاد مشارکت‌کننده، و صفحه‌ای که سرور بعد از ثبت آن می‌فرستد.
    const SUGGEST_PATH = "/suggest/translation";
    const SENT_PATH = "/account/suggestions";
    const PENDING_PATH = "/account/suggestions/pending";
    const FORM_PATHS = ["/book/translate/new", "/book/translate/edit", SUGGEST_PATH];

    const FAILED = "انجام نشد. اتصال را بررسی کنید؛ اگر ادامه داشت صفحه را تازه کنید و دوباره وارد شوید.";

    // بلوک‌هایی که درخواستشان هنوز در راه است (کلیک دوم نادیده گرفته می‌شود).
    const busy = new Set();

    // ---------- ارتباط با سرور ----------

    async function request(url, options) {
        const response = await fetch(url, { credentials: "same-origin", ...options });

        if (!response.ok) throw new Error(`HTTP ${response.status}`);

        const doc = new DOMParser().parseFromString(await response.text(), "text/html");

        return { doc, url: new URL(response.url, location.href) };
    }

    function post(form, data) {
        return request(form.getAttribute("action"), {
            method: "POST",
            body: new URLSearchParams(data),
        });
    }

    // پاسخ باید همین صفحه باشد، نه مثلاً صفحه‌ی ورود (وقتی نشست تمام شده).
    function ensureSamePage(result) {
        if (result.url.pathname !== location.pathname) throw new Error("unexpected page");
    }

    // ---------- به‌روز کردن صفحه ----------

    // یک متن تکراری می‌تواند چند بار در صفحه باشد و همه یک id دارند.
    function blocksWithId(root, id) {
        return root.querySelectorAll(`[id="${CSS.escape(id)}"]`);
    }

    // تغییر را انجام می‌دهد و نمی‌گذارد بلوک anchor روی صفحه جابه‌جا شود.
    function keepPosition(anchor, change) {
        const before = anchor.getBoundingClientRect().top;
        const next = change() ?? anchor;
        const moved = next.getBoundingClientRect().top - before;

        if (moved !== 0) window.scrollBy({ top: moved, behavior: "instant" });

        return next;
    }

    function headerHeight() {
        return document.querySelector(".site-header")?.offsetHeight ?? 0;
    }

    // کارهایی که اسکریپت‌های دیگر فقط هنگام بارگذاری صفحه انجام می‌دهند.
    function decorate(root) {
        window.applyCallouts?.(root);
        window.decorateCodeBlocks?.(root);
        window.markExternalLinks?.(root);
        window.ensureEditToggle?.();
    }

    // اگر عنوانی ترجمه شد، فهرست‌های کناری و نام تب هم به‌روز می‌شوند.
    function syncTitles(doc) {
        document.querySelectorAll('.outline a[href^="#"]').forEach((link) => {
            const fresh = doc.querySelector(
                `.outline a[href="${CSS.escape(link.getAttribute("href"))}"]`,
            );

            if (fresh) link.innerHTML = fresh.innerHTML;
        });

        const current = document.querySelector(".toc li.current");
        const fresh = doc.querySelector(".toc li.current");

        if (current && fresh) {
            current.className = fresh.className;
            current.innerHTML = fresh.innerHTML;
        }

        document.title = doc.title;
    }

    function applyChapter(doc, id) {
        const olds = [...blocksWithId(document, id)];
        const news = [...blocksWithId(doc, id)];

        if (olds.length === 0 || news.length !== olds.length) return false;

        const added = [];

        olds.forEach((old, index) => {
            const next = document.importNode(news[index], true);

            keepPosition(old, () => {
                old.replaceWith(next);
                return next;
            });
            added.push(next);
        });

        added.forEach(decorate);
        syncTitles(doc);

        return true;
    }

    // صفحه‌ی پیش‌نویس‌ها: همین صفحه‌ی فهرست دوباره گرفته می‌شود (نشانی‌اش ?page=…
    // دارد) و کل محتوا جایگزین می‌شود: کارت تأییدشده می‌رود، کارت بعدی جایش می‌آید.
    async function applyDrafts(hash) {
        const { doc, url } = await request(location.href);
        const current = document.querySelector("main.container");
        const fresh = doc.querySelector("main.container");

        if (url.pathname !== DRAFTS_PATH || !current || !fresh) return false;

        const y = window.scrollY;
        const cards = [...current.querySelectorAll(".draft")];
        const index = cards.findIndex((card) => card.id === `d-${hash}`);
        const oldTop = cards[index]?.getBoundingClientRect().top;

        current.replaceChildren(
            ...[...fresh.children].map((child) => document.importNode(child, true)),
        );
        window.scrollTo({ top: y, behavior: "instant" });

        // کارت تأییدشده رفت و بالایش بیرون از دید بود: کارت بعدی از ابتدا
        // زیر هدر نشان داده می‌شود، نه از وسط.
        const next = current.querySelectorAll(".draft")[index];
        const top = headerHeight() + 8;

        if (next && oldTop < top && !document.getElementById(`d-${hash}`)) {
            window.scrollBy({
                top: next.getBoundingClientRect().top - top,
                behavior: "instant",
            });
        }

        return true;
    }

    // `false` یعنی نشد؛ آن وقت کل صفحه تازه می‌شود.
    async function apply(doc, hash) {
        if (location.pathname !== DRAFTS_PATH) return applyChapter(doc, `b-${hash}`);

        try {
            return await applyDrafts(hash);
        } catch {
            return false;
        }
    }

    // ---------- پیام کوتاه پایین صفحه ----------

    let toastTimer;

    // success: کادر سبز؛ link: یک لینک کنار پیام.
    function toast(message, { success = false, link = null } = {}) {
        document.querySelector(".action-toast")?.remove();

        const box = document.createElement("div");
        box.className = success ? "action-toast is-success" : "action-toast";
        box.setAttribute("role", success ? "status" : "alert");
        box.textContent = message;

        if (link) {
            const anchor = document.createElement("a");
            anchor.href = link.href;
            anchor.textContent = link.text;
            box.append(" ", anchor);
        }

        document.body.appendChild(box);
        clearTimeout(toastTimer);
        toastTimer = setTimeout(() => box.remove(), 6000);
    }

    // ---------- پیشنهاد ثبت‌شده‌ی مشارکت‌کننده ----------

    // متن کتاب تا تأیید مدیر عوض نمی‌شود؛ فقط نشان می‌دهیم که پیشنهاد در صف است.
    function paintSuggested(hash) {
        blocksWithId(document, `b-${hash}`).forEach((block) => {
            block.classList.add("has-suggestion");

            const badge = block.querySelector("a.badge");

            if (badge) badge.textContent = "پیشنهاد شما در انتظار بازبینی است";
        });
    }

    function markSuggested(hash) {
        paintSuggested(hash);
        toast("پیشنهاد شما ثبت شد و پس از بازبینی منتشر می‌شود.", {
            success: true,
            link: { href: SENT_PATH, text: "پیشنهادهای من" },
        });
    }

    // ---------- تأیید بازبینی / بازگشت به پیش‌نویس ----------

    // ظاهر دکمه و بلوک را برای وضعیت داده‌شده تنظیم می‌کند.
    function paintStatus(blocks, reviewed) {
        const title = reviewed ? "بازگشت به پیش‌نویس" : "تأیید بازبینی";

        blocks.forEach((block) => {
            block.classList.toggle("is-reviewed", reviewed);
            block.classList.toggle("is-draft", !reviewed);

            const form = block.querySelector(`form[action="${STATUS_PATH}"]`);

            if (!form) return;

            form.querySelector('input[name="status"]').value = reviewed ? "draft" : "reviewed";

            const button = form.querySelector("button");
            button.title = title;
            button.setAttribute("aria-label", title);
        });
    }

    // رنگ و برچسب همان لحظه عوض می‌شود و ذخیره در پس‌زمینه انجام می‌شود.
    // اگر ذخیره نشد، به حالت قبل برمی‌گردد.
    async function toggleStatus(form) {
        const data = new FormData(form);
        const hash = data.get("hash");
        const reviewed = data.get("status") === "reviewed";

        if (busy.has(hash)) return;
        busy.add(hash);

        const blocks = [...blocksWithId(document, `b-${hash}`)];
        paintStatus(blocks, reviewed);

        try {
            const result = await post(form, data);
            ensureSamePage(result);

            const saved = result.doc.getElementById(`b-${hash}`);

            if (saved?.classList.contains("is-reviewed") !== reviewed) {
                throw new Error("status not saved");
            }
        } catch {
            paintStatus(blocks, !reviewed);
            toast(FAILED);
        } finally {
            busy.delete(hash);
        }
    }

    // ---------- حذف ترجمه و تأیید در صفحه‌ی پیش‌نویس‌ها ----------

    async function sendAndReplace(form) {
        const data = new FormData(form);
        const hash = data.get("hash");

        if (busy.has(hash)) return;
        busy.add(hash);

        const card = form.closest(".block-translated, .draft");
        card?.classList.add("is-pending");

        try {
            const result = await post(form, data);
            ensureSamePage(result);

            if (!(await apply(result.doc, hash))) location.reload();
        } catch {
            card?.classList.remove("is-pending");
            toast(FAILED);
        } finally {
            busy.delete(hash);
        }
    }

    // confirm.js زودتر اجرا می‌شود؛ اگر کاربر «انصراف» زد، کاری نمی‌کنیم.
    document.addEventListener("submit", (event) => {
        if (event.defaultPrevented) return;

        const form = event.target;
        const action = form.getAttribute("action");
        let handler = null;

        if (action === STATUS_PATH) handler = toggleStatus;
        if (action === DELETE_PATH || action === DRAFT_REVIEW_PATH) handler = sendAndReplace;

        if (!handler) return;

        event.preventDefault();
        handler(form);
    });

    // ---------- افزودن و ویرایش در یک پنجره روی همین صفحه ----------

    let editor = null;

    function isDirty() {
        const box = editor?.dialog.querySelector(".translate-box");

        return Boolean(box) && box.value !== editor.initial;
    }

    function closeEditor(force = false) {
        if (!editor) return;
        if (!force && isDirty() && !window.confirm("تغییرات ذخیره‌نشده از بین برود؟")) return;

        const { dialog, id } = editor;
        editor = null;
        dialog.close();
        dialog.remove();

        // فوکوس برمی‌گردد روی دکمه‌ی همان بلوک، بدون اسکرول.
        document
            .getElementById(id)
            ?.querySelector(".btn-edit, a.badge")
            ?.focus({ preventScroll: true });
    }

    function showError(dialog, message) {
        let alert = dialog.querySelector(".dialog-error");

        if (!alert) {
            alert = document.createElement("div");
            alert.className = "alert error dialog-error";
            alert.setAttribute("role", "alert");
            dialog.prepend(alert);
        }

        alert.textContent = message;
        dialog.scrollTop = 0;
    }

    // فرم و هشدارهای صفحه‌ی ترجمه را داخل پنجره می‌گذارد.
    function fillEditor(doc) {
        const main = doc.querySelector("main.container");
        const { dialog } = editor;

        dialog.classList.remove("is-loading");
        dialog.replaceChildren(
            ...[...main.children].map((child) => document.importNode(child, true)),
        );

        const cancel = document.createElement("button");
        cancel.type = "button";
        cancel.className = "btn-outline translate-cancel";
        cancel.textContent = "انصراف";
        cancel.addEventListener("click", () => closeEditor());
        dialog.querySelector(".translate-back")?.replaceWith(cancel);

        const box = dialog.querySelector(".translate-box");
        editor.initial = box.value;
        box.focus({ preventScroll: true });
    }

    async function openEditor(url) {
        if (editor) return;

        const hash = url.searchParams.get("hash");
        const id = `${url.searchParams.get("back") === DRAFTS_PATH ? "d" : "b"}-${hash}`;

        const dialog = document.createElement("dialog");
        dialog.className = "translate-dialog is-loading";
        dialog.setAttribute("aria-label", "ترجمه‌ی بلوک");
        dialog.textContent = "در حال بارگذاری…";
        // کلید Escape
        dialog.addEventListener("cancel", (event) => {
            event.preventDefault();
            closeEditor();
        });
        document.body.appendChild(dialog);
        dialog.showModal();

        const current = { dialog, id, hash, initial: "" };
        editor = current;

        try {
            const result = await request(url);

            // کاربر پیش از رسیدن پاسخ پنجره را بسته است.
            if (editor !== current) return;

            if (!FORM_PATHS.includes(result.url.pathname)) throw new Error("unexpected page");

            fillEditor(result.doc);
        } catch {
            if (editor !== current) return;

            closeEditor(true);
            toast(FAILED);
        }
    }

    async function save(form) {
        const current = editor;
        const button = form.querySelector('button[type="submit"]');

        if (button.disabled) return;

        const label = button.textContent;
        button.disabled = true;
        button.textContent = "در حال ذخیره…";

        const data = new FormData(form);
        // مرورگر در ارسال معمولی خط جدید را CRLF می‌فرستد؛ همان را نگه می‌داریم.
        data.set("translate-box", data.get("translate-box").replace(/\r?\n/g, "\r\n"));

        try {
            const result = await post(form, data);

            if (editor !== current) return;

            // خطای اعتبارسنجی: سرور دوباره به صفحه‌ی فرم می‌فرستد.
            if (FORM_PATHS.includes(result.url.pathname)) {
                const error = result.doc.querySelector(".alert.error");
                showError(current.dialog, error?.textContent ?? FAILED);
            } else if (
                result.url.pathname === SENT_PATH &&
                result.url.searchParams.get("sent") === "1"
            ) {
                closeEditor(true);
                markSuggested(current.hash);
                return;
            } else {
                ensureSamePage(result);
                closeEditor(true);

                if (!(await apply(result.doc, current.hash))) location.reload();
                return;
            }
        } catch {
            if (editor === current) showError(current.dialog, FAILED);
        }

        // متن نوشته‌شده در کادر می‌ماند تا دوباره تلاش شود.
        button.disabled = false;
        button.textContent = label;
    }

    // بعد از تازه کردن صفحه هم نشان‌ها برمی‌گردند. فقط صفحه‌ای که لینک
    // پیشنهاد دارد (یعنی مشارکت‌کننده) می‌پرسد.
    async function loadSuggested() {
        if (!document.querySelector(`.prose-content a[href^="${SUGGEST_PATH}"]`)) return;

        try {
            const response = await fetch(PENDING_PATH, { credentials: "same-origin" });

            if (!response.ok) return;

            (await response.json()).forEach(paintSuggested);
        } catch {
            // فقط نشان است؛ اگر نیامد، صفحه مثل قبل کار می‌کند.
        }
    }

    loadSuggested();

    document.addEventListener("click", (event) => {
        // Ctrl+کلیک و مانند آن مثل قبل صفحه‌ی فرم را در تب جدید باز می‌کند.
        if (event.defaultPrevented || event.button !== 0) return;
        if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
        if (!("showModal" in HTMLDialogElement.prototype)) return;

        const link = event.target instanceof Element ? event.target.closest("a[href]") : null;

        if (!link) return;

        const url = new URL(link.href, location.href);

        if (url.origin !== location.origin || !FORM_PATHS.includes(url.pathname)) return;

        event.preventDefault();
        openEditor(url);
    });

    document.addEventListener("submit", (event) => {
        if (!editor || !editor.dialog.contains(event.target)) return;

        event.preventDefault();
        save(event.target);
    });

    document.addEventListener("keydown", (event) => {
        const isSave = (event.ctrlKey || event.metaKey) && event.key === "Enter";

        if (!isSave || !editor) return;

        const form = editor.dialog.querySelector(".translate-form");

        if (form) {
            event.preventDefault();
            form.requestSubmit();
        }
    });

    window.addEventListener("beforeunload", (event) => {
        if (isDirty()) {
            event.preventDefault();
            event.returnValue = "";
        }
    });
})();
