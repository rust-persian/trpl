const STORAGE_KEY = "edit-mode";

function readSaved() {
    try {
        return localStorage.getItem(STORAGE_KEY) === "1";
    } catch {
        return false;
    }
}

function save(on) {
    try {
        localStorage.setItem(STORAGE_KEY, on ? "1" : "0");
    } catch {
        // حالت خصوصی مرورگر: ذخیره نشود، ولی برنامه کار می‌کند.
    }
}

// دکمه وقتی ساخته می‌شود که صفحه دکمه‌ی ترجمه داشته باشد. block-actions.js بعد از
// ثبت اولین ترجمه‌ی صفحه دوباره این تابع را صدا می‌زند.
function ensureEditToggle() {
    const header = document.querySelector(".site-header .container");
    const hasActions = document.querySelector(".prose-content .block-actions");

    if (!header || !hasActions || header.querySelector(".edit-toggle")) return;

    const button = document.createElement("button");
    button.type = "button";
    button.className = "edit-toggle";

    const apply = (on) => {
        document.body.classList.toggle("edit-mode", on);
        button.textContent = on ? "پایان ویرایش" : "ویرایش";
        button.setAttribute("aria-pressed", String(on));
    };

    apply(readSaved());

    button.addEventListener("click", () => {
        const on = !document.body.classList.contains("edit-mode");

        apply(on);
        save(on);
    });

    header.appendChild(button);
}

window.ensureEditToggle = ensureEditToggle;

ensureEditToggle();
