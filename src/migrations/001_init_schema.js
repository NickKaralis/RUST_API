// migrations/001_initial_schema.js
(() => {
    const portfolio = db.getSiblingDB("portfolio");

    portfolio.users.createIndex(
        { email_normalized: 1 },
        { name: "users_email_unique", unique: true }
    );

    portfolio.sessions.createIndex(
        { token_hash: 1 },
        { name: "sessions_token_hash_unique", unique: true }
    );

    portfolio.sessions.createIndex(
        { expires_at: 1 },
        { name: "sessions_expiry", expireAfterSeconds: 0 }
    );

    portfolio.projects.createIndex(
        { slug: 1 },
        { name: "projects_slug_unique", unique: true }
    );

    portfolio.projects.createIndex(
        { status: 1, display_order: 1 },
        { name: "projects_status_display_order" }
    );

    portfolio.services.createIndex(
        { slug: 1 },
        { name: "services_slug_unique", unique: true }
    );

    portfolio.services.createIndex(
        { status: 1, display_order: 1 },
        { name: "services_status_display_order" }
    );

    print("Migration 001 applied to portfolio.");
})();