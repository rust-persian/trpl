const ICON_EYE =
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/><circle cx="12" cy="12" r="3"/></svg>';

const ICON_EYE_OFF =
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49"/><path d="M14.084 14.158a3 3 0 0 1-4.242-4.242"/><path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143"/><path d="m2 2 20 20"/></svg>';

const ICON_PLAY =
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="14" height="14" fill="currentColor" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polygon points="6 3 20 12 6 21 6 3"/></svg>';

const PLAYGROUND_URL = "https://play.rust-lang.org/execute";
const FERRIS_BASE = "/book/img/ferris/";

// فلگ‌هایی که فریس نشان می‌دهند. runnable: کنار فریس دکمه‌ی اجرا هم بیاید.
const FERRIS_KINDS = {
    does_not_compile: {
        file: "does_not_compile.svg",
        tone: "danger",
        label: "این کد کامپایل نمی‌شود",
        runnable: true,
        runLabel: "نمایش خطا",
        expectError: true,
    },
    panics: {
        file: "panics.svg",
        tone: "warning",
        label: "این کد در زمان اجرا panic می‌کند",
        runnable: true,
        runLabel: "اجرا",
        expectError: false,
    },
    not_desired_behavior: {
        file: "not_desired_behavior.svg",
        tone: "warning",
        label: "این کد رفتار دلخواه را ندارد",
        runnable: true,
        runLabel: "اجرا",
        expectError: false,
    },
};

// بلوک‌هایی که با این فلگ‌ها دکمه‌ی اجرا نمی‌گیرند.
const SKIP_RUN = ["ignore", "no_run", "noplayground", "compile_fail"];

// رویدادهایی که روی کد بخش «پروژه‌ها» مسدود می‌شوند (کپی، برش، منوی راست‌کلیک، کشیدن متن).
const BLOCKED_EVENTS = ["copy", "cut", "contextmenu", "dragstart"];

// ---------- خواندن زبان و فلگ‌ها از کلاس <code> ----------
// کلاس مثل language-rust,ignore,does_not_compile است.
function readInfo(code) {
    const cls = [...code.classList].find((c) => c.startsWith("language-"));
    const info = cls ? cls.slice("language-".length) : "";
    const parts = info
        .split(",")
        .map((part) => part.trim())
        .filter(Boolean);

    return { lang: parts[0] ?? "", flags: new Set(parts.slice(1)) };
}

// ---------- آماده‌سازی کد برای Playground ----------
// Playground به fn main نیاز دارد. اگر کد نداشت، مثل rustdoc دورش می‌پیچیم
// و خطوط #![...] را بیرون از main نگه می‌داریم.
function prepareSource(source) {
    if (/\bfn\s+main\s*\(/.test(source)) {
        return source;
    }

    const attributes = [];
    const body = [];

    for (const line of source.split("\n")) {
        if (line.trimStart().startsWith("#![")) {
            attributes.push(line);
        } else {
            body.push(line);
        }
    }

    return `${attributes.join("\n")}\nfn main() {\n${body.join("\n")}\n}\n`;
}

async function runOnPlayground(source) {
    const response = await fetch(PLAYGROUND_URL, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
            channel: "stable",
            mode: "debug",
            edition: "2024",
            crateType: "bin",
            tests: false,
            backtrace: false,
            code: prepareSource(source),
        }),
        signal: AbortSignal.timeout(30000),
    });

    if (!response.ok) {
        throw new Error(`HTTP ${response.status}`);
    }

    return response.json();
}

// خطوط وضعیت cargo (Compiling، Finished، Running) برای خواننده اضافه‌اند.
function cleanStderr(text) {
    return text
        .split("\n")
        .filter((line) => !/^\s*(Compiling|Finished|Running)\s/.test(line))
        .join("\n")
        .trim();
}

// ---------- پنل خروجی زیر کد ----------
function appendLines(parent, text) {
    for (const line of text.split("\n")) {
        const row = document.createElement("div");
        row.className = "out-line";

        const trimmed = line.trimStart();

        if (/^error([\[:])/.test(trimmed)) {
            row.classList.add("out-err");
        } else if (/^warning([\[:])/.test(trimmed)) {
            row.classList.add("out-warn");
        } else if (/^(note|help):/.test(trimmed)) {
            row.classList.add("out-note");
        } else if (trimmed.startsWith("-->")) {
            row.classList.add("out-gut");
        } else if (/^\d*\s*\|\s*[\^-]/.test(trimmed)) {
            row.classList.add("out-err");
        }

        // یک خط خالی بدون محتوا ارتفاعش صفر می‌شود؛ فاصله‌ی ثابت می‌گذاریم.
        row.textContent = line === "" ? "\u00a0" : line;
        parent.appendChild(row);
    }
}

function outputBox(pre) {
    let box = pre.querySelector(":scope > .code-output");

    if (box) {
        return box;
    }

    box = document.createElement("div");
    box.className = "code-output";

    const head = document.createElement("div");
    head.className = "code-output-head";

    const status = document.createElement("span");
    status.className = "code-output-status";
    status.dir = "auto";

    const close = document.createElement("button");
    close.type = "button";
    close.className = "code-output-close";
    close.textContent = "بستن";
    close.addEventListener("click", () => box.remove());

    head.append(status, close);

    const body = document.createElement("div");
    body.className = "code-output-body";

    box.append(head, body);
    pre.appendChild(box);

    return box;
}

// parts: [{ text, className }]
function showOutput(pre, state, statusText, parts) {
    const box = outputBox(pre);

    box.dataset.state = state;
    box.querySelector(".code-output-status").textContent = statusText;

    const body = box.querySelector(".code-output-body");
    body.replaceChildren();

    for (const part of parts) {
        const block = document.createElement("div");

        block.className = part.className;
        appendLines(block, part.text);
        body.appendChild(block);
    }
}

function showResult(pre, result, expectError) {
    const stdout = (result.stdout ?? "").trimEnd();
    const stderr = cleanStderr(result.stderr ?? "");
    const parts = [];

    if (stdout) {
        parts.push({ text: stdout, className: "out-stdout" });
    }

    if (stderr) {
        parts.push({ text: stderr, className: "out-stderr" });
    }

    if (result.success) {
        if (parts.length === 0) {
            parts.push({
                text: "برنامه چیزی چاپ نکرد.",
                className: "out-empty",
            });
        }

        showOutput(pre, "ok", "اجرا موفق بود ✓", parts);
        return;
    }

    if (parts.length === 0) {
        parts.push({
            text: result.exitDetail || "اجرا ناموفق بود.",
            className: "out-stderr",
        });
    }

    if (expectError) {
        showOutput(pre, "expected", "خطای کامپایلر (مورد انتظار)", parts);
    } else {
        showOutput(pre, "error", "اجرا با خطا مواجه شد", parts);
    }
}

// ---------- ساخت دکمه‌ها ----------
function makeFerris(kind) {
    const info = FERRIS_KINDS[kind];

    const box = document.createElement("span");
    box.className = `code-ferris ${info.tone}`;
    box.title = info.label;

    const img = document.createElement("img");
    img.className = "ferris-icon";
    img.src = FERRIS_BASE + info.file;
    img.alt = info.label;

    const text = document.createElement("span");
    text.className = "code-ferris-label";
    text.dir = "rtl";
    text.textContent = info.label;

    box.append(img, text);

    return box;
}

function makeRunButton(pre, code, runLabel, expectError) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "code-run";
    button.title = "اجرا با Rust Playground";
    button.setAttribute("aria-label", runLabel);

    const icon = document.createElement("span");
    icon.className = "code-run-icon";
    icon.innerHTML = ICON_PLAY;

    const label = document.createElement("span");
    label.textContent = runLabel;

    button.append(icon, label);

    button.addEventListener("click", async () => {
        if (button.disabled) return;

        button.disabled = true;
        label.textContent = "در حال اجرا…";
        showOutput(pre, "loading", "در حال اجرا روی Rust Playground…", []);

        try {
            // textContent خطوط مخفی را هم دارد؛ برای اجرا همه‌ی کد لازم است.
            const result = await runOnPlayground(code.textContent);

            showResult(pre, result, expectError);
        } catch {
            showOutput(pre, "error", "اتصال برقرار نشد", [
                {
                    text: "ارتباط با Rust Playground ممکن نشد. اینترنت را بررسی کنید و دوباره تلاش کنید.",
                    className: "out-empty",
                },
            ]);
        } finally {
            button.disabled = false;
            label.textContent = runLabel;
        }
    });

    return button;
}

// ---------- جلوگیری از کپی کد در بخش «پروژه‌ها» ----------
// خواننده‌ی پروژه باید کد را خودش تایپ کند. انتخاب متن با CSS
// (projects.css) بسته شده؛ اینجا کپی، برش، راست‌کلیک و کشیدن متن
// هم روی خود <code> مسدود می‌شود. پنل خروجی بیرون از <code> است،
// پس پیام خطاها همچنان قابل انتخاب‌اند.
function blockCopying(code) {
    for (const type of BLOCKED_EVENTS) {
        code.addEventListener(type, (event) => event.preventDefault());
    }
}

// ---------- هر بلوک کد ----------
// root: کل صفحه یا فقط یک بخش (پیش‌نمایش پروژه بعد از هر به‌روزرسانی).
// هر <pre> فقط یک بار دکمه می‌گیرد.
function decorateCodeBlocks(root = document) {
    root.querySelectorAll(".prose-content pre").forEach((pre) => {
        const code = pre.querySelector("code");
        if (!code) return;

        if (pre.dataset.decorated) return;
        pre.dataset.decorated = "1";

        const { lang, flags } = readInfo(code);

        // CSS نام زبان بالای کادر را از همین‌جا می‌خواند.
        pre.dataset.lang = lang;

        // کد داخل <details class="project-code"> یعنی بخش پروژه‌ها.
        const inProject = pre.closest(".project-code") !== null;

        const tools = document.createElement("div");
        tools.className = "code-tools";

        // فریس یا دکمه‌ی اجرا (فقط برای Rust)
        if (lang === "rust") {
            const ferrisKind = Object.keys(FERRIS_KINDS).find((kind) =>
                flags.has(kind),
            );

            if (ferrisKind) {
                const info = FERRIS_KINDS[ferrisKind];

                tools.appendChild(makeFerris(ferrisKind));

                if (info.runnable) {
                    tools.appendChild(
                        makeRunButton(pre, code, info.runLabel, info.expectError),
                    );
                }
            } else if (!SKIP_RUN.some((flag) => flags.has(flag))) {
                tools.appendChild(makeRunButton(pre, code, "اجرا", false));
            }
        }

        // دکمه‌ی چشم: اگر سرور کلاس has-hidden گذاشته، یا هر جا که
        // خود کد خط پنهان (<span class="boring">) دارد.
        const hasHidden =
            pre.classList.contains("has-hidden") ||
            code.querySelector(".boring") !== null;

        if (hasHidden) {
            pre.classList.add("has-hidden");

            const eye = document.createElement("button");
            eye.type = "button";
            eye.className = "code-eye";
            eye.title = "نمایش خطوط پنهان";
            eye.setAttribute("aria-label", "نمایش خطوط پنهان");
            eye.setAttribute("aria-pressed", "false");
            eye.innerHTML = ICON_EYE;

            eye.addEventListener("click", () => {
                const shown = pre.classList.toggle("show-hidden");
                const label = shown ? "پنهان کردن خطوط" : "نمایش خطوط پنهان";

                eye.innerHTML = shown ? ICON_EYE_OFF : ICON_EYE;
                eye.title = label;
                eye.setAttribute("aria-label", label);
                eye.setAttribute("aria-pressed", String(shown));
            });

            tools.appendChild(eye);
        }

        if (inProject) {
            // پروژه‌ها: بدون دکمه‌ی کپی، و کپی با کیبورد و منو هم بسته است.
            blockCopying(code);
        } else {
            const copy = document.createElement("button");
            copy.type = "button";
            copy.className = "code-copy";
            copy.textContent = "کپی";

            copy.addEventListener("click", async () => {
                try {
                    await navigator.clipboard.writeText(code.innerText);
                    copy.textContent = "کپی شد ✓";
                } catch {
                    copy.textContent = "خطا";
                }
                setTimeout(() => {
                    copy.textContent = "کپی";
                }, 1500);
            });

            tools.appendChild(copy);
        }

        pre.appendChild(tools);
    });
}

window.decorateCodeBlocks = decorateCodeBlocks;

decorateCodeBlocks();
