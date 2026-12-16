// به هر بلوک کد داخل فصل یک دکمه‌ی «کپی» اضافه می‌کند.
document.querySelectorAll(".prose-content pre").forEach((pre) => {
    const code = pre.querySelector("code");
    if (!code) return;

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

    pre.appendChild(button);
});
