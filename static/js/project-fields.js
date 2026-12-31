// بخش‌های بالای فرم پروژه:
// - پیش‌نیازها: جستجو، نمایش موارد انتخاب‌شده و شمارنده‌ی هر فصل.
// - crate ها: برای هر crate یک ردیف. متنی که به سرور می‌رود همان textarea است
//   (هر خط «نام|نسخه|دلیل»)، پس سرور و project-form.js تغییری نمی‌کنند.

(() => {
    const form = document.querySelector(".project-form");

    if (!form) return;

    // ---------- پیش‌نیازها ----------

    const search = document.getElementById("prereq-search");
    const selected = document.getElementById("prereq-selected");
    const empty = document.getElementById("prereq-empty");
    const groups = [...form.querySelectorAll(".prereq-group")];

    // «۴.۱» و «4.1» هر دو پیدا شوند.
    function normalize(text) {
        return text
            .replace(/[۰-۹]/g, (digit) => String("۰۱۲۳۴۵۶۷۸۹".indexOf(digit)))
            .replace(/ي/g, "ی")
            .replace(/ك/g, "ک")
            .toLowerCase()
            .trim();
    }

    function updateSelected() {
        if (!selected) return;

        selected.textContent = "";

        for (const group of groups) {
            const checked = [...group.querySelectorAll("input:checked")];
            const count = group.querySelector(".prereq-group-count");

            count.textContent = checked.length.toLocaleString("fa-IR");
            count.hidden = checked.length === 0;

            for (const input of checked) {
                const button = document.createElement("button");

                button.type = "button";
                button.className = "prereq-remove";
                button.title = "حذف از پیش‌نیازها";

                for (const part of input.parentElement.querySelectorAll(".prereq-label, bdi")) {
                    button.append(part.cloneNode(true));
                }

                button.addEventListener("click", () => {
                    input.checked = false;
                    // project-form.js با این رویداد «ذخیره‌نشده» را می‌فهمد.
                    input.dispatchEvent(new Event("change", { bubbles: true }));
                });

                selected.append(button);
            }
        }

        selected.hidden = selected.childElementCount === 0;
    }

    // قبل از جستجو کدام گروه‌ها باز بودند.
    let openBefore = null;

    function filter() {
        const query = normalize(search.value);
        let found = 0;

        if (query && !openBefore) {
            openBefore = groups.map((group) => group.open);
        }

        groups.forEach((group, index) => {
            const groupName = normalize(group.querySelector(".prereq-group-name").textContent);
            let visible = 0;

            for (const label of group.querySelectorAll(".check")) {
                const match =
                    !query ||
                    groupName === query ||
                    normalize(label.textContent).includes(query);

                label.hidden = !match;

                if (match) visible += 1;
            }

            group.hidden = visible === 0;
            found += visible;

            if (query) {
                group.open = visible > 0;
            } else if (openBefore) {
                group.open = openBefore[index] || group.querySelector("input:checked") !== null;
            }
        });

        if (!query) openBefore = null;

        empty.hidden = found > 0;
    }

    if (search && selected && empty) {
        search.hidden = false;
        search.addEventListener("input", filter);

        // Enter در کادر جستجو نباید کل فرم را ذخیره کند.
        search.addEventListener("keydown", (event) => {
            if (event.key === "Enter") event.preventDefault();
        });

        form.addEventListener("change", (event) => {
            if (event.target.name === "prereq") updateSelected();
        });

        updateSelected();
    }

    // ---------- crate ها ----------

    const editor = document.getElementById("crate-editor");
    const source = form.querySelector(".crates-box");

    if (!editor || !source) return;

    const MAX_CRATES = 15;

    const rows = document.createElement("div");
    const addButton = document.createElement("button");

    rows.className = "crate-rows";
    addButton.type = "button";
    addButton.className = "crate-add";
    addButton.textContent = "+ افزودن crate";

    function syncSource() {
        source.value = [...rows.children]
            .map((row) =>
                [...row.querySelectorAll("input")].map((input) => input.value.trim()),
            )
            .filter((values) => values.some(Boolean))
            .map(([name, version, reason]) =>
                [name.replaceAll("|", ""), version.replaceAll("|", ""), reason].join("|"),
            )
            .join("\n");

        addButton.disabled = rows.childElementCount >= MAX_CRATES;
    }

    function cell(className, placeholder, dir, value, maxLength) {
        const input = document.createElement("input");

        input.type = "text";
        input.className = className;
        input.placeholder = placeholder;
        input.setAttribute("aria-label", placeholder);
        input.dir = dir;
        input.autocomplete = "off";
        input.spellcheck = false;
        input.maxLength = maxLength;
        input.value = value;

        return input;
    }

    function addRow(name = "", version = "", reason = "") {
        const row = document.createElement("div");
        const remove = document.createElement("button");

        row.className = "crate-row";
        remove.type = "button";
        remove.className = "crate-remove";
        remove.textContent = "حذف";

        remove.addEventListener("click", () => {
            row.remove();
            syncSource();
            form.dispatchEvent(new Event("change"));
            addButton.focus();
        });

        row.append(
            cell("crate-name-input", "نام (مثلاً serde)", "ltr", name, 64),
            cell("crate-version-input", "نسخه", "ltr", version, 30),
            cell("crate-reason", "دلیل استفاده", "auto", reason, 200),
            remove,
        );
        rows.append(row);

        return row;
    }

    for (const line of source.value.split("\n")) {
        if (!line.trim()) continue;

        const [name, version = "", ...reason] = line.split("|");

        addRow(name.trim(), version.trim(), reason.join("|").trim());
    }

    addButton.addEventListener("click", () => {
        const row = addRow();

        syncSource();
        row.querySelector("input").focus();
    });

    // اول textarea به‌روز می‌شود، بعد رویداد به فرم می‌رسد.
    rows.addEventListener("input", syncSource);

    // Enter در یک ردیف نباید فرم را ذخیره کند.
    rows.addEventListener("keydown", (event) => {
        if (event.key === "Enter" && event.target.matches("input")) {
            event.preventDefault();
        }
    });

    addButton.disabled = rows.childElementCount >= MAX_CRATES;

    source.closest(".field").hidden = true;
    editor.append(rows, addButton);
})();
