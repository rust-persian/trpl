const ICON_EYE =
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/><circle cx="12" cy="12" r="3"/></svg>';

const ICON_EYE_OFF =
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49"/><path d="M14.084 14.158a3 3 0 0 1-4.242-4.242"/><path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143"/><path d="m2 2 20 20"/></svg>';

document.querySelectorAll(".prose-content pre").forEach((pre) => {
    const code = pre.querySelector("code");
    if (!code) return;

    const tools = document.createElement("div");
    tools.className = "code-tools";

    if (pre.classList.contains("has-hidden")) {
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

    const button = document.createElement("button");
    button.type = "button";
    button.className = "code-copy";
    button.textContent = "کپی";

    button.addEventListener("click", async () => {
        try {
            await navigator.clipboard.writeText(code.innerText);
            button.textContent = "کپی شد ✓";
        } catch {
            button.textContent = "خطا";
        }
        setTimeout(() => {
            button.textContent = "کپی";
        }, 1500);
    });

    tools.appendChild(button);
    pre.appendChild(tools);
});
