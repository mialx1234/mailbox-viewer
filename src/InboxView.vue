<script setup lang="ts">
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";

interface EmailHeader {
  uid: number;
  subject: string;
  from: string;
  date: string;
}

interface Credentials {
  email: string;
  password: string;
}

const props = withDefaults(defineProps<{
  initialEmails?: EmailHeader[];
  totalCount?: number;
  account: string;
  credentials: Credentials;
}>(), {
  initialEmails: () => [],
  totalCount: 0,
});

const emit = defineEmits<{
  logout: [];
}>();

const PER_PAGE = 20;

const emails = ref<EmailHeader[]>(props.initialEmails);
const total = ref(props.totalCount);
const currentPage = ref(1);
const loading = ref(false);
const error = ref("");

const totalPages = computed(() => Math.max(1, Math.ceil(total.value / PER_PAGE)));

const pageWindow = computed(() => {
  const pages: number[] = [];
  const tp = totalPages.value;
  let start = Math.max(1, currentPage.value - 2);
  let end = Math.min(tp, start + 4);
  if (end - start < 4) start = Math.max(1, end - 4);
  for (let i = start; i <= end; i++) pages.push(i);
  return pages;
});

async function goToPage(page: number) {
  if (page < 1 || page > totalPages.value || page === currentPage.value || loading.value) return;

  loading.value = true;
  error.value = "";

  try {
    const raw = await invoke<EmailHeader[] | { headers: EmailHeader[]; total: number }>(
      "fetch_inbox",
      {
        email: props.credentials.email,
        password: props.credentials.password,
        page,
        perPage: PER_PAGE,
      }
    );
    if (Array.isArray(raw)) {
      emails.value = raw;
      total.value = raw.length;
    } else {
      emails.value = raw.headers ?? [];
      total.value = raw.total ?? raw.headers?.length ?? 0;
    }
    currentPage.value = page;
  } catch (e) {
    error.value = String(e);
  } finally {
    loading.value = false;
  }
}

function formatDate(raw: string): string {
  try {
    return new Date(raw).toLocaleString(undefined, {
      month: "short",
      day: "numeric",
      hour: "2-digit",
      minute: "2-digit",
    });
  } catch {
    return raw;
  }
}

function decodeSubject(subject: string): string {
  try {
    return subject.replace(
      /=\?([^?]+)\?([BbQq])\?([^?]*)\?=/g,
      (_match, charset, encoding, encoded) => {
        if (encoding.toUpperCase() === "B") {
          const bytes = atob(encoded);
          const arr = new Uint8Array([...bytes].map((c) => c.charCodeAt(0)));
          return new TextDecoder(charset).decode(arr);
        }
        if (encoding.toUpperCase() === "Q") {
          const cleaned = encoded.replace(/_/g, " ").replace(/=([0-9A-Fa-f]{2})/g, (_: string, hex: string) =>
            String.fromCharCode(parseInt(hex, 16))
          );
          return cleaned;
        }
        return encoded;
      }
    );
  } catch {
    return subject;
  }
}

function senderName(from: string): string {
  const match = from.match(/^"?([^"<]+)"?\s*</);
  if (match) return match[1].trim();
  return from.split("@")[0];
}

const rangeLabel = computed(() => {
  const start = (currentPage.value - 1) * PER_PAGE + 1;
  const end = Math.min(currentPage.value * PER_PAGE, total.value);
  return `${start}–${end} of ${total.value}`;
});
</script>

<template>
  <main class="inbox-frame">
    <div class="drag-bar" data-tauri-drag-region></div>

    <header class="inbox-header">
      <div class="header-left">
        <div class="avatar">{{ account[0].toUpperCase() }}</div>
        <div class="account-info">
          <span class="app-name">Mailbox Viewer</span>
          <span class="account-email">{{ account }}</span>
        </div>
      </div>
      <div class="header-right">
        <span class="email-count">{{ total }} messages</span>
        <button class="logout-btn" @click="emit('logout')">Sign out</button>
      </div>
    </header>

    <div v-if="loading" class="loading-overlay">
      <div class="spinner"></div>
      <span>Loading page {{ currentPage }}…</span>
    </div>

    <div v-if="error" class="error-banner">{{ error }}</div>

    <div class="email-list" :class="{ dimmed: loading }">
      <div
        v-for="email in emails"
        :key="email.uid"
        class="email-row"
      >
        <div class="sender-avatar">
          {{ senderName(email.from)[0].toUpperCase() }}
        </div>
        <div class="email-content">
          <div class="email-top">
            <span class="sender">{{ senderName(email.from) }}</span>
            <span class="date">{{ formatDate(email.date) }}</span>
          </div>
          <div class="subject">{{ decodeSubject(email.subject) }}</div>
        </div>
      </div>
    </div>

    <footer class="pagination-bar">
      <span class="range-label">{{ rangeLabel }}</span>

      <div class="page-controls">
        
        <button
          class="page-btn nav-btn"
          :disabled="currentPage === 1 || loading"
          @click="goToPage(currentPage - 1)"
          title="Previous page"
        >
          ‹
        </button>

        <template v-if="pageWindow[0] > 1">
          <button class="page-btn" @click="goToPage(1)" :disabled="loading">1</button>
          <span v-if="pageWindow[0] > 2" class="ellipsis">…</span>
        </template>

        <button
          v-for="p in pageWindow"
          :key="p"
          class="page-btn"
          :class="{ active: p === currentPage }"
          :disabled="loading"
          @click="goToPage(p)"
        >
          {{ p }}
        </button>

        <template v-if="pageWindow[pageWindow.length - 1] < totalPages">
          <span v-if="pageWindow[pageWindow.length - 1] < totalPages - 1" class="ellipsis">…</span>
          <button class="page-btn" @click="goToPage(totalPages)" :disabled="loading">{{ totalPages }}</button>
        </template>

        <button
          class="page-btn nav-btn"
          :disabled="currentPage === totalPages || loading"
          @click="goToPage(currentPage + 1)"
          title="Next page"
        >
          ›
        </button>
      </div>
    </footer>
  </main>
</template>

<style scoped>
.inbox-frame {
  width: 100vw;
  height: 100vh;
  background: #f9f9f9;
  border-radius: 12px;
  overflow: hidden;
  display: flex;
  flex-direction: column;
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

.inbox-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 24px 14px 80px;
  background: #ffffff;
  border-bottom: 1px solid #ebebeb;
  min-height: 58px;
  flex-shrink: 0;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 12px;
}

.avatar {
  width: 34px;
  height: 34px;
  border-radius: 50%;
  background: linear-gradient(to right, #c471ed, #4fc3f7);
  color: white;
  font-weight: 700;
  font-size: 15px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.account-info {
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.app-name {
  font-size: 13px;
  font-weight: 600;
  color: #333;
}

.account-email {
  font-size: 11px;
  color: #999;
}

.header-right {
  display: flex;
  align-items: center;
  gap: 16px;
}

.email-count {
  font-size: 12px;
  color: #aaa;
}

.logout-btn {
  font-size: 12px;
  padding: 6px 14px;
  border-radius: 999px;
  border: 1px solid #ddd;
  background: white;
  color: #666;
  cursor: pointer;
  transition: background 0.15s, color 0.15s;
}

.logout-btn:hover {
  background: #f3f3f3;
  color: #333;
}

.loading-overlay {
  position: absolute;
  inset: 58px 0 52px 0;
  background: rgba(249, 249, 249, 0.75);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 12px;
  z-index: 10;
  font-size: 13px;
  color: #888;
}

.spinner {
  width: 28px;
  height: 28px;
  border: 3px solid #e0d8f5;
  border-top-color: #c471ed;
  border-radius: 50%;
  animation: spin 0.7s linear infinite;
}

@keyframes spin {
  to { transform: rotate(360deg); }
}

.dimmed {
  opacity: 0.4;
  pointer-events: none;
  user-select: none;
}

.error-banner {
  background: #fff0f0;
  color: #c0392b;
  font-size: 12px;
  padding: 8px 24px;
  border-bottom: 1px solid #fdd;
  flex-shrink: 0;
}

.email-list {
  flex: 1;
  overflow-y: auto;
  transition: opacity 0.15s;
}

.email-list::-webkit-scrollbar {
  width: 6px;
}

.email-list::-webkit-scrollbar-track {
  background: transparent;
}

.email-list::-webkit-scrollbar-thumb {
  background: #ddd;
  border-radius: 99px;
}

.email-row {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 14px 24px;
  background: white;
  border-bottom: 1px solid #f0f0f0;
  cursor: pointer;
  transition: background 0.12s;
}

.email-row:hover {
  background: #fafafa;
}

.sender-avatar {
  width: 38px;
  height: 38px;
  border-radius: 50%;
  background: linear-gradient(135deg, #c471ed33, #4fc3f733);
  color: #7b61c4;
  font-weight: 700;
  font-size: 15px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  border: 1px solid #e8e0f5;
}

.email-content {
  flex: 1;
  min-width: 0;
}

.email-top {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  margin-bottom: 3px;
}

.sender {
  font-size: 13px;
  font-weight: 600;
  color: #222;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 65%;
}

.date {
  font-size: 11px;
  color: #bbb;
  flex-shrink: 0;
  margin-left: 8px;
}

.subject {
  font-size: 13px;
  color: #666;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.pagination-bar {
  flex-shrink: 0;
  height: 52px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 24px 0 80px;
  background: #ffffff;
  border-top: 1px solid #ebebeb;
}

.range-label {
  font-size: 12px;
  color: #aaa;
}

.page-controls {
  display: flex;
  align-items: center;
  gap: 4px;
}

.page-btn {
  min-width: 30px;
  height: 30px;
  padding: 0 6px;
  border: 1px solid #e8e8e8;
  border-radius: 6px;
  background: white;
  color: #555;
  font-size: 13px;
  cursor: pointer;
  transition: background 0.12s, color 0.12s, border-color 0.12s;
  display: flex;
  align-items: center;
  justify-content: center;
}

.page-btn:hover:not(:disabled):not(.active) {
  background: #f3f3f3;
  border-color: #ccc;
}

.page-btn.active {
  background: linear-gradient(to right, #c471ed, #6c9fff);
  color: white;
  border-color: transparent;
  font-weight: 600;
  cursor: default;
}

.page-btn:disabled {
  opacity: 0.35;
  cursor: not-allowed;
}

.nav-btn {
  font-size: 18px;
  line-height: 1;
}

.ellipsis {
  font-size: 13px;
  color: #bbb;
  padding: 0 2px;
  user-select: none;
}
</style>