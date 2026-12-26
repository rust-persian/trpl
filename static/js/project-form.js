// فرم افزودن / ویرایش پروژه:
// - ذخیره بدون ترک صفحه (fetch)؛ Ctrl + Enter و Ctrl + S هم ذخیره می‌کنند.
// - پروژه‌ی جدید بعد از اولین ذخیره به «ویرایش» تبدیل می‌شود.
// - پیش‌نمایش زنده‌ی متن (رندر سمت سرور، مثل صفحه‌ی واقعی، با همان صفحه‌بندی).
// - ادیتور تمام‌صفحه (با نوار ذخیره‌ی خودش).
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

    let fullscreen = false;

    function setFullscreenUi(on) {
        fullscreen = on;
        shell.classList.toggle("is-fullscreen", on);
        document.body.classList.toggle("editor-fullscreen", on);
        fullscreenButton.setAttribute("aria-pressed", String(on));
        fullscreenButton.textContent = on ? "خروج از تمام‌صفحه" : "تمام‌صفحه";
    }

    async function enterFullscreen() {
        // اول لایه‌ی CSS (روی همه‌ی مرورگرها کار می‌کند)، بعد تمام‌صفحه‌ی خود مرورگر.
        setFullscreenUi(true);

        if (shell.requestFullscreen) {
            try {
                await shell.requestFullscreen();
            } catch {
                // مرورگر قبول نکرد؛ همان لایه‌ی CSS کافی است.
            }
        }

        box.focus();
    }

    function leaveFullscreen() {
        if (!fullscreen) return;

        setFullscreenUi(false);

        if (document.fullscreenElement) {
            document.exitFullscreen().catch(() => {});
        }
    }

    fullscreenButton.addEventListener("click", () => {
        if (fullscreen) {
            leaveFullscreen();
        } else {
            enterFullscreen();
        }
    });

    // کاربر با Esc از تمام‌صفحه‌ی مرورگر بیرون آمد.
    document.addEventListener("fullscreenchange", () => {
        if (!document.fullscreenElement && fullscreen) {
            setFullscreenUi(false);
        }
    });

    // اگر فقط لایه‌ی CSS باشد، مرورگر Esc را نمی‌گیرد؛ خودمان می‌بندیم.
    document.addEventListener("keydown", (event) => {
        if (event.key === "Escape" && fullscreen && !document.fullscreenElement) {
            leaveFullscreen();
        }
    });

    // ---------- پیش‌نمایش ----------

    let previewOn = false;
    let previewTimer = 0;
    let previewController = null;
    let previewRequestId = 0;
    let previewPage = 1;
    let previewLabel = "";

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
    }

    async function refreshPreview() {
        const requestId = ++previewRequestId;

        if (previewController) previewController.abort();
        previewController = new AbortController();

        previewStatus.textContent = "در حال به‌روزرسانی…";

        try {
            const response = await fetch("/admin/projects/preview", {
                method: "POST",
                headers: {
                    "Content-Type": "application/x-www-form-urlencoded;charset=UTF-8",
                    "X-Requested-With": "fetch",
                },
                body: new URLSearchParams({
                    body: box.value,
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
