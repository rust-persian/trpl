// فرم افزودن / ویرایش پروژه:
// - ذخیره بدون ترک صفحه (fetch)؛ Ctrl + Enter و Ctrl + S هم ذخیره می‌کنند.
// - پروژه‌ی جدید بعد از اولین ذخیره به «ویرایش» تبدیل می‌شود.
// - پیش‌نمایش زنده‌ی متن (رندر سمت سرور، مثل صفحه‌ی واقعی، با همان صفحه‌بندی).
// - دکمه‌ی کنار هر بلوک پیش‌نمایش، همان بخش را در ادیتور پیدا می‌کند.
// - دکمه‌ی «صفحه‌ی بعد» نشانه‌ی صفحه‌بندی را در متن می‌گذارد.
// - ادیتور تمام‌صفحه داخل پنجره‌ی مرورگر (با نوار ذخیره‌ی خودش).
// - اگر تغییر ذخیره‌نشده باشد، مرورگر قبل از خروج هشدار می‌دهد.
//
// همه‌چیز داخل یک تابع است تا متغیرها با اسکریپت‌های دیگر تداخل نکنند.

(() => {
    const form = document.querySelector(".project-form");
    const shell = document.getElementById("editor-shell");

    if (!form || !shell) return;

    const box = document.getElementById("project-body");
    const saveButton = document.getElementById("save-btn");
    const statusEl = document.getElementById("save-status");
    const alertBox = document.getElementById("form-alert");
    const previewButton = document.getElementById("editor-preview-btn");
    const breakButton = document.getElementById("editor-break-btn");
    const fullscreenButton = document.getElementById("editor-fullscreen-btn");
    const previewPane = document.getElementById("editor-preview");
    const previewContent = document.getElementById("preview-content");
    const previewStatus = document.getElementById("preview-status");
    const previewPager = document.getElementById("preview-pager");

    if (
        !box ||
        !saveButton ||
        !statusEl ||
        !alertBox ||
        !previewButton ||
        !breakButton ||
        !fullscreenButton ||
        !previewPane ||
        !previewContent ||
        !previewStatus ||
        !previewPager
    ) {
        return;
    }

    const saveLabel = saveButton.textContent;
    const wide = window.matchMedia("(min-width: 64rem)");

    let saving = false;
    let dirtyTimer = 0;

    // ---------- وضعیت ----------

    function setStatus(text, state) {
        statusEl.textContent = text;

        if (state) {
            statusEl.dataset.state = state;
        } else {
            delete statusEl.dataset.state;
        }
    }

    function showError(message) {
        alertBox.textContent = message;
        alertBox.hidden = false;
        setStatus(message, "error");
    }

    function hideError() {
        alertBox.hidden = true;
        alertBox.textContent = "";
    }

    // ---------- تشخیص تغییر ذخیره‌نشده ----------
    // فیلد id (که بعد از اولین ذخیره‌ی پروژه‌ی جدید اضافه می‌شود) حساب نمی‌شود.

    function serialize() {
        const params = new URLSearchParams(new FormData(form));

        params.delete("id");

        return params.toString();
    }

    let savedSnapshot = serialize();

    function isDirty() {
        return serialize() !== savedSnapshot;
    }

    function scheduleDirtyCheck() {
        clearTimeout(dirtyTimer);

        dirtyTimer = setTimeout(() => {
            if (saving) return;

            if (isDirty()) {
                setStatus("تغییرات ذخیره‌نشده", "dirty");
            } else if (statusEl.dataset.state === "dirty") {
                setStatus("", null);
            }
        }, 300);
    }

    form.addEventListener("input", scheduleDirtyCheck);
    form.addEventListener("change", scheduleDirtyCheck);

    window.addEventListener("beforeunload", (event) => {
        if (!saving && isDirty()) {
            event.preventDefault();
            event.returnValue = "";
        }
    });

    // ---------- تمام‌صفحه ----------
    // عمداً از Fullscreen API مرورگر استفاده نمی‌کنیم: آن حالت نوار وظیفه و
    // تب‌ها را پنهان می‌کند و رفت‌وآمد به ادیتور سیستم سخت می‌شود. ادیتور فقط
    // داخل پنجره‌ی مرورگر بزرگ می‌شود، پس Alt + Tab و عوض کردن تب آزاد است.

    let fullscreen = false;

    function setFullscreen(on) {
        fullscreen = on;
        shell.classList.toggle("is-fullscreen", on);
        document.body.classList.toggle("editor-fullscreen", on);
        fullscreenButton.setAttribute("aria-pressed", String(on));
        fullscreenButton.textContent = on ? "خروج از تمام‌صفحه" : "تمام‌صفحه";
        fullscreenButton.title = on ? "خروج (Esc)" : "بزرگ کردن ادیتور در همین پنجره";
    }

    function leaveFullscreen() {
        if (!fullscreen) return;

        setFullscreen(false);

        // بعد از خروج، صفحه روی ادیتور بماند نه بالای فرم.
        shell.scrollIntoView({ block: "start" });
    }

    fullscreenButton.addEventListener("click", () => {
        if (fullscreen) {
            leaveFullscreen();
        } else {
            setFullscreen(true);
        }

        box.focus({ preventScroll: true });
    });

    document.addEventListener("keydown", (event) => {
        if (event.key === "Escape" && fullscreen) {
            leaveFullscreen();
            box.focus({ preventScroll: true });
        }
    });

    setFullscreen(false);

    // ---------- پیش‌نمایش ----------

    let previewOn = false;
    let previewTimer = 0;
    let previewController = null;
    let previewRequestId = 0;
    let previewPage = 1;
    let previewLabel = "";
    // متنی که پیش‌نمایشِ روی صفحه از آن ساخته شده است.
    let previewSource = "";

    function updatePreviewButton() {
        previewButton.setAttribute("aria-pressed", String(previewOn));

        if (!previewOn) {
            previewButton.textContent = "پیش‌نمایش";
        } else {
            previewButton.textContent = wide.matches
                ? "بستن پیش‌نمایش"
                : "بازگشت به ویرایش";
        }
    }

    // کد بلوک‌ها (دکمه‌ی کپی / اجرا / چشم) و کادرهای نکته را مثل صفحه‌ی واقعی بساز.
    function decoratePreview() {
        if (typeof window.decorateCodeBlocks === "function") {
            window.decorateCodeBlocks(previewContent);
        }

        if (typeof window.applyCallouts === "function") {
            window.applyCallouts(previewContent);
        }

        addJumpButtons();
    }

    async function refreshPreview() {
        const requestId = ++previewRequestId;

        if (previewController) previewController.abort();
        previewController = new AbortController();

        previewStatus.textContent = "در حال به‌روزرسانی…";

        const source = box.value;

        try {
            const response = await fetch("/admin/projects/preview", {
                method: "POST",
                headers: {
                    "Content-Type": "application/x-www-form-urlencoded;charset=UTF-8",
                    "X-Requested-With": "fetch",
                },
                body: new URLSearchParams({
                    body: source,
                    page: String(previewPage),
                }),
                credentials: "same-origin",
                signal: previewController.signal,
            });

            if (response.redirected || !response.ok) {
                throw new Error("bad response");
            }

            const reply = await response.json();

            // جواب قدیمی‌تر از درخواست جدیدتر نباید جایش را بگیرد.
            if (requestId !== previewRequestId) return;

            const top = previewPane.scrollTop;

            previewSource = source;
            previewContent.innerHTML = reply.content;
            previewPager.innerHTML = reply.pager;
            previewPage = reply.page;
            previewLabel = reply.label;
            decoratePreview();
            previewPane.scrollTop = top;
            previewStatus.textContent = previewLabel;
        } catch (error) {
            if (error && error.name === "AbortError") return;

            if (requestId === previewRequestId) {
                previewStatus.textContent =
                    "پیش‌نمایش بارگذاری نشد (شاید نشست شما تمام شده است).";
            }
        }
    }

    function setPreview(on) {
        previewOn = on;
        shell.classList.toggle("show-preview", on);
        previewPane.hidden = !on;
        updatePreviewButton();

        if (on) {
            refreshPreview();
        } else {
            clearTimeout(previewTimer);

            if (previewController) previewController.abort();

            box.focus();
        }
    }

    // ---------- رفتن از پیش‌نمایش به ادیتور ----------

    const JUMP_ICON = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="7"/><circle cx="12" cy="12" r="2.5"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3"/></svg>`;

    let highlight = null;
    let highlightTimer = 0;

    function addJumpButtons() {
        previewContent.querySelectorAll(".preview-block").forEach((block) => {
            const button = document.createElement("button");

            // type="button" لازم است، وگرنه کلیک کل فرم را ذخیره می‌کند.
            button.type = "button";
            button.className = "preview-jump";
            button.title = "پیدا کردن در ادیتور";
            button.setAttribute("aria-label", "پیدا کردن این بخش در ادیتور");
            button.innerHTML = JUMP_ICON;

            block.append(button);
        });
    }

    // جای شروع خط شماره‌ی line (از صفر) در متن.
    function lineStart(text, line) {
        let index = 0;

        for (let i = 0; i < line; i++) {
            const next = text.indexOf("\n", index);

            if (next === -1) return text.length;

            index = next + 1;
        }

        return index;
    }

    function lineEnd(text, line) {
        const next = text.indexOf("\n", lineStart(text, line));

        return next === -1 ? text.length : next;
    }

    // پیش‌نمایش کمی دیرتر از تایپ به‌روز می‌شود. پس اول خودِ متن بلوک را
    // در ادیتور می‌گردیم (نزدیک‌ترین به جای قبلی) و اگر خودش عوض شده بود،
    // به همان شماره‌ی خط می‌رویم.
    function findBlock(firstLine, lastLine) {
        const oldStart = lineStart(previewSource, firstLine);
        const source = previewSource.slice(
            oldStart,
            lineEnd(previewSource, lastLine),
        );
        const text = box.value;

        let best = -1;
        let found = source ? text.indexOf(source) : -1;

        while (found !== -1) {
            if (best === -1 || Math.abs(found - oldStart) < Math.abs(best - oldStart)) {
                best = found;
            }

            found = text.indexOf(source, found + 1);
        }

        if (best !== -1) {
            return { start: best, end: best + source.length };
        }

        return {
            start: lineStart(text, firstLine),
            end: lineEnd(text, lastLine),
        };
    }

    // textarea نمی‌گوید یک حرف در چه ارتفاعی است (خط‌های بلند می‌شکنند).
    // پس یک کپی نامرئی با همان قلم و عرض می‌سازیم و روی آن اندازه می‌گیریم.
    function measure(start, end) {
        const style = getComputedStyle(box);
        const mirror = document.createElement("div");
        const marked = document.createElement("span");

        for (const property of [
            "direction",
            "unicodeBidi",
            "fontFamily",
            "fontSize",
            "fontWeight",
            "fontStyle",
            "letterSpacing",
            "wordSpacing",
            "lineHeight",
            "tabSize",
            "textAlign",
            "textIndent",
            "paddingTop",
            "paddingRight",
            "paddingBottom",
            "paddingLeft",
        ]) {
            mirror.style[property] = style[property];
        }

        Object.assign(mirror.style, {
            position: "absolute",
            top: "0",
            left: "0",
            width: `${box.clientWidth}px`,
            boxSizing: "border-box",
            visibility: "hidden",
            whiteSpace: "pre-wrap",
            overflowWrap: "break-word",
        });

        marked.textContent = box.value.slice(start, end) || " ";
        mirror.append(box.value.slice(0, start), marked, box.value.slice(end));
        box.parentElement.append(mirror);

        const top =
            marked.getBoundingClientRect().top - mirror.getBoundingClientRect().top;
        const height = marked.getBoundingClientRect().height;

        mirror.remove();

        return { top, height };
    }

    function removeHighlight() {
        clearTimeout(highlightTimer);

        if (highlight) highlight.remove();

        highlight = null;
    }

    // یک کادر رنگی چند لحظه روی بخش پیداشده می‌ماند. متن «انتخاب» نمی‌شود،
    // تا با تایپ کردن، ناخواسته کل بلوک پاک نشود.
    function showHighlight(top, height) {
        removeHighlight();

        // فقط قسمتی که داخل کادر متن دیده می‌شود.
        const visibleTop = Math.max(top - box.scrollTop, 0);
        const visibleBottom = Math.min(
            top - box.scrollTop + height,
            box.clientHeight,
        );

        highlight = document.createElement("div");
        highlight.className = "editor-highlight";
        highlight.style.top = `${box.offsetTop + box.clientTop + visibleTop}px`;
        highlight.style.left = `${box.offsetLeft + box.clientLeft}px`;
        highlight.style.width = `${box.clientWidth}px`;
        highlight.style.height = `${Math.max(visibleBottom - visibleTop, 0)}px`;

        box.parentElement.append(highlight);
        highlightTimer = setTimeout(removeHighlight, 2000);
    }

    function jumpToEditor(firstLine, lastLine) {
        const { start, end } = findBlock(firstLine, lastLine);

        // صفحه‌ی باریک: ادیتور پشت پیش‌نمایش پنهان است.
        if (!wide.matches) setPreview(false);

        box.focus({ preventScroll: true });
        box.setSelectionRange(start, start);

        if (!fullscreen) box.scrollIntoView({ block: "center" });

        // یک فریم صبر می‌کنیم تا مرورگر کار اسکرول خودش را تمام کند.
        requestAnimationFrame(() => {
            const { top, height } = measure(start, end);

            box.scrollTop = Math.max(top - box.clientHeight / 4, 0);
            showHighlight(top, height);
        });
    }

    previewContent.addEventListener("click", (event) => {
        const button = event.target.closest(".preview-jump");

        if (!button) return;

        const block = button.closest(".preview-block");

        jumpToEditor(Number(block.dataset.line), Number(block.dataset.lastLine));
    });

    // با تایپ یا اسکرول، کادر رنگی دیگر سر جایش نیست.
    for (const type of ["input", "wheel", "touchstart"]) {
        box.addEventListener(type, removeHighlight, { passive: true });
    }

    // ---------- صفحه‌بندی پیش‌نمایش ----------

    async function showPreviewPage(page) {
        if (!Number.isInteger(page) || page < 1) return;

        previewPage = page;
        clearTimeout(previewTimer);
        await refreshPreview();
        previewPane.scrollTop = 0;
    }

    function jumpToTypedPage() {
        const input = document.getElementById("preview-jump-input");

        if (input) showPreviewPage(Number(input.value));
    }

    // دکمه‌ها با هر پیش‌نمایش دوباره ساخته می‌شوند؛ پس روی خود کادر گوش می‌دهیم.
    previewPager.addEventListener("click", (event) => {
        const button = event.target.closest("button");

        if (!button) return;

        if (button.dataset.previewPage) {
            showPreviewPage(Number(button.dataset.previewPage));
        } else if (button.hasAttribute("data-preview-jump")) {
            jumpToTypedPage();
        }
    });

    // Enter در کادر «برو به صفحه» نباید کل فرم را ذخیره کند.
    previewPager.addEventListener("keydown", (event) => {
        if (event.key === "Enter" && event.target.matches("input")) {
            event.preventDefault();
            jumpToTypedPage();
        }
    });

    previewButton.addEventListener("click", () => setPreview(!previewOn));

    if (wide.addEventListener) {
        wide.addEventListener("change", updatePreviewButton);
    }

    box.addEventListener("input", () => {
        if (!previewOn) return;

        clearTimeout(previewTimer);
        previewTimer = setTimeout(refreshPreview, 500);
    });

    // ---------- صفحه‌ی بعد ----------
    // صفحه‌بندی دست ادمین است: سرور فقط جایی که این خط نوشته شده باشد
    // صفحه‌ی جدید می‌سازد.

    const PAGE_BREAK = "<!-- pagebreak -->";

    // آیا position داخل یک کادر کد (``` یا ~~~) است؟
    function insideCode(text, position) {
        let fence = "";

        for (const line of text.slice(0, position).split("\n")) {
            const match = line.match(/^\s*(`{3,}|~{3,})(.*)$/);

            if (!match) continue;

            const [, marks, rest] = match;

            if (!fence) {
                fence = marks;
            } else if (marks.startsWith(fence) && !rest.trim()) {
                fence = "";
            }
        }

        return fence !== "";
    }

    function insertPageBreak() {
        // صفحه‌ی باریک: ادیتور پشت پیش‌نمایش پنهان است.
        if (previewOn && !wide.matches) setPreview(false);

        const text = box.value;
        // اولِ خطی که مکان‌نما روی آن است.
        const start = text.slice(0, box.selectionStart).lastIndexOf("\n") + 1;

        box.focus({ preventScroll: true });

        if (insideCode(text, start)) {
            setStatus("داخل کادر کد نمی‌شود صفحه را برید.", "error");
            return;
        }

        const before = text.slice(0, start);
        const after = text.slice(start);
        // بالا و پایین نشانه یک خط خالی می‌ماند.
        const lead = !before || before.endsWith("\n\n") ? "" : "\n";
        const tail = after.startsWith("\n") ? "\n" : "\n\n";
        const insert = `${lead}${PAGE_BREAK}${tail}`;

        box.setSelectionRange(start, start);

        // execCommand قدیمی است ولی Ctrl + Z را سالم نگه می‌دارد.
        if (!document.execCommand("insertText", false, insert)) {
            box.setRangeText(insert, start, start, "end");
            box.dispatchEvent(new Event("input", { bubbles: true }));
        }
    }

    breakButton.addEventListener("click", insertPageBreak);

    // ---------- ذخیره ----------

    // بعد از اولین ذخیره‌ی پروژه‌ی جدید، فرم را به «ویرایش» تبدیل می‌کند.
    function becomeEditForm(id) {
        if (form.elements.namedItem("id")) return;

        const input = document.createElement("input");

        input.type = "hidden";
        input.name = "id";
        input.value = String(id);
        form.prepend(input);

        form.action = "/admin/projects/edit";

        try {
            history.replaceState(null, "", `/admin/projects/edit?id=${id}`);
        } catch {
            // آدرس عوض نشد؛ مهم نیست، ذخیره‌ها همچنان درست کار می‌کنند.
        }
    }

    async function save() {
        if (saving) return;

        // فیلدهای required ممکن است زیر لایه‌ی تمام‌صفحه باشند؛ اول بیرون بیا.
        if (!form.checkValidity()) {
            leaveFullscreen();
            form.reportValidity();
            return;
        }

        saving = true;
        saveButton.disabled = true;
        saveButton.textContent = "در حال ذخیره…";
        setStatus("در حال ذخیره…", "saving");
        hideError();

        const snapshot = serialize();
        let reply = null;
        let message = "";

        try {
            const response = await fetch(form.action, {
                method: "POST",
                headers: {
                    "Content-Type": "application/x-www-form-urlencoded;charset=UTF-8",
                    "X-Requested-With": "fetch",
                    Accept: "application/json",
                },
                body: new URLSearchParams(new FormData(form)),
                credentials: "same-origin",
            });

            if (response.redirected) {
                // به صفحه‌ی ورود رفته؛ یعنی نشست تمام شده است.
                message =
                    "نشست شما تمام شده است. در یک تب دیگر وارد شوید و دوباره ذخیره کنید (متن شما همین‌جا می‌ماند).";
            } else if (response.status === 403) {
                message =
                    "اجازه‌ی ذخیره ندارید. دسترسی حساب خود را بررسی کنید (متن شما همین‌جا می‌ماند).";
            } else {
                try {
                    reply = await response.json();
                } catch {
                    reply = null;
                }
            }
        } catch {
            message = "ارتباط با سرور برقرار نشد. دوباره تلاش کنید.";
        }

        if (!message) {
            if (reply && reply.ok) {
                if (reply.id) becomeEditForm(reply.id);

                savedSnapshot = snapshot;

                const time = new Date().toLocaleTimeString("fa-IR", {
                    hour: "2-digit",
                    minute: "2-digit",
                });

                // اگر هنگام ذخیره چیزی تایپ شده، همچنان «ذخیره‌نشده» است.
                if (isDirty()) {
                    setStatus("تغییرات ذخیره‌نشده", "dirty");
                } else {
                    setStatus(`ذخیره شد ✓ (${time})`, "saved");
                }
            } else if (reply && reply.error) {
                message = reply.error;
            } else {
                message = "پاسخ سرور نامعتبر بود. دوباره تلاش کنید.";
            }
        }

        saving = false;
        saveButton.disabled = false;
        saveButton.textContent = saveLabel;

        if (message) {
            // خطا معمولاً مربوط به فیلدهای بالای صفحه است؛ از تمام‌صفحه بیرون بیا.
            leaveFullscreen();
            showError(message);
            alertBox.scrollIntoView({ block: "center" });
        }
    }

    form.addEventListener("submit", (event) => {
        event.preventDefault();
        save();
    });

    box.addEventListener("keydown", (event) => {
        if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
            event.preventDefault();
            save();
        }
    });

    // Ctrl + S به‌جای «ذخیره‌ی صفحه» در مرورگر، پروژه را ذخیره کند.
    document.addEventListener("keydown", (event) => {
        const isSave =
            (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s";

        if (isSave) {
            event.preventDefault();
            save();
        }
    });

    updatePreviewButton();
})();
