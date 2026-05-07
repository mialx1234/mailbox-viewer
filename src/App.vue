<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import loginImage from "./assets/login.jpg";
import InboxView from "./InboxView.vue";

interface EmailHeader {
  uid: number;
  subject: string;
  from: string;
  date: string;
}

const email = ref("");
const password = ref("");
const loading = ref(false);
const error = ref("");
const emails = ref<EmailHeader[]>([]);
const totalCount = ref(0);
const loggedIn = ref(false);

async function handleLogin() {
  if (!email.value || !password.value) {
    error.value = "Please enter your email and app password.";
    return;
  }

  error.value = "";
  loading.value = true;

  try {
    const raw = await invoke<EmailHeader[] | { headers: EmailHeader[]; total: number }>(
      "fetch_inbox",
      {
        email: email.value,
        password: password.value,
        page: 1,
        perPage: 20,
      }
    );
    
    if (Array.isArray(raw)) {
      emails.value = raw;
      totalCount.value = raw.length;
    } else {
      emails.value = raw.headers ?? [];
      totalCount.value = raw.total ?? raw.headers?.length ?? 0;
    }
    loggedIn.value = true;
  } catch (e) {
    error.value = String(e);
  } finally {
    loading.value = false;
  }
}

function handleLogout() {
  loggedIn.value = false;
  emails.value = [];
  totalCount.value = 0;
  password.value = "";
}
</script>

<template>
  <InboxView
    v-if="loggedIn"
    :initialEmails="emails"
    :totalCount="totalCount"
    :account="email"
    :credentials="{ email: email, password: password }"
    @logout="handleLogout"
  />

  <main v-else class="app-frame">
    <div class="drag-bar" data-tauri-drag-region></div>

    <section class="login-shell">
      <div class="left-panel">
        <img :src="loginImage" alt="Login illustration" class="login-image" />
      </div>

      <div class="right-panel">
        <div class="form-card">
          <h1>Mailbox Viewer</h1>
          <h2>Welcome back</h2>

          <div class="input-group">
            <label for="email">Gmail address</label>
            <input id="email" v-model="email" type="email" placeholder="yourname@gmail.com" :disabled="loading" />
          </div>

          <div class="input-group">
            <label for="password">App password</label>
            <input id="password" v-model="password" type="password" placeholder="Enter app password" :disabled="loading" @keyup.enter="handleLogin" />
          </div>

          <p v-if="error" class="error-msg">{{ error }}</p>

          <button class="fetch-button" @click="handleLogin" :disabled="loading">
            {{ loading ? "Connecting..." : "Fetch Inbox" }}
          </button>

          <p class="hint">Use a Gmail app password with IMAP enabled.</p>
        </div>
      </div>
    </section>
  </main>
</template>

<style>
html,
body,
#app {
  margin: 0;
  padding: 0;
  width: 100%;
  height: 100%;
  overflow: hidden;
  background: transparent;
}
</style>

<style scoped>
.app-frame {
  width: 100vw;
  height: 100vh;
  overflow: hidden;
  border-radius: 12px;
  background: #ffffff;
  position: relative;
  font-family: "Segoe UI", Arial, sans-serif;
  -webkit-mask-image: -webkit-radial-gradient(white, black);
}

.drag-bar {
  position: absolute;
  top: 0;
  left: 0;
  height: 42px;
  width: 100%;
  z-index: 8;
  cursor: move;
  padding-left: 80px;
  box-sizing: border-box;
}

.login-shell {
  width: 100%;
  height: 100%;
  display: grid;
  grid-template-columns: 1fr 1fr;
  background: #ffffff;
}

.left-panel {
  width: 100%;
  height: 100%;
  overflow: hidden;
}

.login-image {
  width: 100%;
  height: 100%;
  display: block;
  object-fit: cover;
  object-position: center;
}

.right-panel {
  background: #ffffff;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: clamp(28px, 5vw, 72px);
}

.form-card {
  width: 100%;
  max-width: 360px;
  text-align: center;
  position: relative;
  z-index: 10;
}

.form-card h1 {
  margin: 0 0 64px;
  font-size: clamp(28px, 4vw, 38px);
  font-weight: 700;
  color: #4f4f4f;
}

.form-card h2 {
  margin: 0 0 42px;
  font-size: clamp(18px, 2vw, 22px);
  font-weight: 400;
  color: #777;
}

.input-group {
  text-align: left;
  margin-bottom: 24px;
}

.input-group label {
  display: block;
  font-size: 12px;
  color: #888;
  margin-bottom: 6px;
}

.input-group input {
  width: 100%;
  border: none;
  border-bottom: 1px solid #dddddd;
  padding: 9px 0;
  font-size: 15px;
  outline: none;
  color: #333;
  background: transparent;
  box-sizing: border-box;
}

.input-group input:focus {
  border-bottom-color: #666;
}

.input-group input:disabled {
  opacity: 0.5;
}

.error-msg {
  font-size: 12px;
  color: #e05c5c;
  margin: 0 0 12px;
  text-align: left;
}

.fetch-button {
  width: min(190px, 100%);
  margin-top: 22px;
  padding: 13px 18px;
  border: none;
  border-radius: 999px;
  background: linear-gradient(to right, #c471ed, #6c9fff, #4fc3f7);
  background-size: 200% auto;
  color: white;
  font-size: 16px;
  font-weight: 600;
  cursor: pointer;
  transition: background-position 0.4s ease, box-shadow 0.3s ease, transform 0.15s ease;
  box-shadow: 0 4px 18px rgba(196, 113, 237, 0.35);
}

.fetch-button:hover:not(:disabled) {
  background-position: right center;
  box-shadow: 0 6px 24px rgba(108, 159, 255, 0.5);
  transform: translateY(-1px);
}

.fetch-button:active:not(:disabled) {
  transform: translateY(0px);
  box-shadow: 0 3px 12px rgba(196, 113, 237, 0.3);
}

.fetch-button:disabled {
  opacity: 0.7;
  cursor: not-allowed;
}

.hint {
  margin-top: 34px;
  font-size: 12px;
  color: #999;
  line-height: 1.5;
}

@media (max-width: 780px) {
  .login-shell {
    grid-template-columns: 1fr;
  }

  .left-panel {
    height: 42vh;
    min-height: 260px;
  }

  .right-panel {
    min-height: 58vh;
  }

  .form-card h1 {
    margin-bottom: 36px;
  }

  .form-card h2 {
    margin-bottom: 32px;
  }
}
</style>