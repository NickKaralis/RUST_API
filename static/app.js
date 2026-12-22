"use strict";

// Password visibility

document.querySelectorAll("[data-password-toggle]").forEach(button => {

    const input = document.getElementById(button.dataset.passwordToggle);

    if (!input) return;

    button.hidden = false;

    button.addEventListener("click", () => {

        const visible = input.type === "text";

        input.type = visible ? "password" : "text";

        button.textContent = visible ? "Show" : "Hide";

        button.setAttribute("aria-pressed", String(!visible));
    });
});


// Form handling

document.querySelectorAll("[data-auth-form]").forEach(form => {

    form.addEventListener("submit", async event => {

        event.preventDefault();

        const button = form.querySelector('button[type="submit"]');
        const status = form.querySelector("[data-form-status]");

        if (button.disabled) return;

        const originalLabel = button.textContent;

        button.disabled = true;
        button.textContent = "Please wait...";

        status.hidden = true;
        status.textContent = "";

        try {

            const response = await fetch(form.action, {
                method: "POST",
                body: new URLSearchParams(new FormData(form)),
                credentials: "same-origin"
            });

            // Successful login

            if (
                form.dataset.authForm === "login" &&
                response.ok &&
                response.redirected &&
                new URL(response.url).pathname === "/"
            ) {
                window.location.assign("/");
                return;
            }

            // Successful account creation

            if (
                form.dataset.authForm === "create" &&
                response.status === 201
            ) {
                showStatus("Account created successfully.");
                form.reset();
                return;
            }

            // Handle server responses

            const messages = {
                400: "Please check the information you entered.",
                401: "Authentication failed. Please check your credentials or sign in again.",
                403: "You do not have permission to perform this action.",
                409: "An account with this email already exists.",
                429: "Too many requests. Please try again shortly.",
                500: "A server error occurred. Please try again later."
            };

            showStatus(
                messages[response.status] ||
                "Unable to complete your request."
            );

        } catch {

            showStatus("Unable to connect to the server.");

        } finally {

            button.disabled = false;
            button.textContent = originalLabel;
        }

        function showStatus(message) {
            status.textContent = message;
            status.hidden = false;
        }
    });
});