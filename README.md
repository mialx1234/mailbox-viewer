# Mailbox Viewer

A lightweight desktop email client built with [Tauri](https://tauri.app/), [Vue 3](https://vuejs.org/), and Rust. It connects to your Gmail inbox over IMAP and displays your most recent emails in a clean, paginated interface.

---

## Features

- Gmail IMAP login using an app password
- Fetches up to 150 most recent emails
- Paginated inbox — 20 emails per page
- Decodes encoded subjects (Base64 / Quoted-Printable)
- Native desktop window with drag bar and rounded corners

---

## Requirements

- [Node.js](https://nodejs.org/) (v18+)
- [Rust](https://www.rust-lang.org/tools/install) (stable)
- [Tauri CLI](https://tauri.app/start/)
- A Gmail account with **IMAP enabled** and an **App Password** generated

---

## Getting Started

### 1. Enable IMAP and create a Gmail App Password

1. Go to your Google Account → **Security**
2. Enable **2-Step Verification** if not already on
3. Go to **App Passwords** and generate one for "Mail"
4. In Gmail settings → **See all settings** → **Forwarding and POP/IMAP** → enable IMAP

### 2. Install dependencies

```bash
npm install
```

### 3. Run in development

```bash
npm run tauri dev
```

### 4. Build for production

```bash
npm run tauri build
```

---

## Project Structure

```
src/
├── App.vue          # Login screen and session state
├── InboxView.vue    # Inbox list with pagination
└── assets/
    └── login.jpg    # Login page illustration

src-tauri/
└── src/
    └── lib.rs       # Tauri command: fetch_inbox (IMAP logic)
```

---

## How It Works

When you log in, `App.vue` calls the Rust `fetch_inbox` command with your credentials and `page: 1, perPage: 20`. The Rust backend:

1. Connects to `imap.gmail.com:993` over TLS
2. Searches for all message sequence numbers
3. Sorts them newest-first and caps at **150**
4. Slices the requested page and fetches only those headers
5. Returns `{ headers, total }` to the frontend

Navigating pages triggers a new `fetch_inbox` call for that page slice — only 20 headers are downloaded at a time.

---

## Notes

- Only Gmail is supported currently (hardcoded to `imap.gmail.com:993`)
- Your password is never stored — it is held in memory only for the duration of the session
- Email bodies are not fetched, only headers (subject, from, date)