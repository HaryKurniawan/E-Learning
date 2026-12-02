<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  import BottomNav from '$lib/components/BottomNav.svelte';
  import { fetchMe, logout } from '$lib/api';
  import { ROLE_LABELS, getInitials } from '$lib/constants';
  import type { User } from '$lib/types';

  let user = $state<User | null>(null);
  let checkingAuth = $state(true);
  let notificationsEnabled = $state(true);
  let toast = $state('');

  function showToast(msg: string) {
    toast = msg;
    setTimeout(() => {
      if (toast === msg) toast = '';
    }, 2200);
  }

  onMount(async () => {
    try {
      user = await fetchMe();
      checkingAuth = false;
    } catch {
      await goto('/login');
    }
  });

  async function handleLogout() {
    try {
      await logout();
    } finally {
      await goto('/login');
    }
  }
</script>

<div class="flex min-h-screen justify-center bg-[#E2E9F7] antialiased">
  <main class="min-h-screen w-full max-w-md bg-[#F3F6FC] px-5 pt-6 pb-28 shadow-[0_20px_60px_-15px_rgba(15,23,42,0.1)]">
    {#if checkingAuth || !user}
      <div class="flex h-[70vh] items-center justify-center text-sm font-medium text-slate-400">
        Memuat profil...
      </div>
    {:else}
      {#if toast}
        <div
          role="status"
          class="fixed bottom-20 left-1/2 z-40 -translate-x-1/2 rounded-full bg-[#13141A] px-5 py-2.5 text-xs font-semibold text-white shadow-xl"
        >
          {toast}
        </div>
      {/if}

      <!-- Top User Card -->
      <section class="flex items-center justify-between gap-3 rounded-[24px] bg-white p-4 shadow-[0_8px_24px_-8px_rgba(15,23,42,0.06)]">
        <div class="flex min-w-0 items-center gap-3.5">
          <div
            class="flex h-12 w-12 shrink-0 items-center justify-center rounded-full bg-gradient-to-b from-[#49A5FF] via-[#2264EA] to-[#1342C7] text-sm font-bold text-white"
          >
            {getInitials(user.name)}
          </div>
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <h1 class="truncate text-base font-bold text-slate-900">{user.name}</h1>
              <span class="rounded-full bg-[#EEF3FF] px-2 py-0.5 text-[10px] font-semibold text-[#2E7CF6]">
                {ROLE_LABELS[user.role]}
              </span>
            </div>
            <p class="truncate text-xs text-slate-400">{user.email}</p>
          </div>
        </div>

        <span class="text-lg text-slate-400">&rsaquo;</span>
      </section>

      <!-- Upgrade to Pro Card (Primary Blue Gradient -> /pricing) -->
      <a
        href="/pricing"
        class="mt-4 flex items-center justify-between gap-3 rounded-[24px] bg-gradient-to-b from-[#49A5FF] via-[#2264EA] to-[#1342C7] p-4 text-white shadow-[0_12px_28px_-8px_rgba(34,100,234,0.42)] transition active:scale-[0.99]"
      >
        <div class="flex min-w-0 items-center gap-3.5">
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-white/15">
            <svg class="h-5 w-5 text-white" viewBox="0 0 24 24" fill="currentColor">
              <path d="M12 2l2.4 6.6L21 11l-6.6 2.4L12 20l-2.4-6.6L3 11l6.6-2.4L12 2z" />
            </svg>
          </div>
          <div class="min-w-0">
            <h2 class="text-sm font-bold">Upgrade to Pro</h2>
            <p class="mt-0.5 line-clamp-2 text-[11px] leading-snug text-sky-100">
              Akses semua kelas premium, sertifikat &amp; mentoring eksklusif.
            </p>
          </div>
        </div>

        <span class="shrink-0 rounded-full border border-white/30 bg-white/15 px-3.5 py-1.5 text-xs font-semibold text-white backdrop-blur-xs">
          Upgrade &rsaquo;
        </span>
      </a>

      <!-- Menu Group 1 -->
      <section class="mt-4 divide-y divide-slate-100 rounded-[24px] bg-white px-4 shadow-[0_8px_24px_-8px_rgba(15,23,42,0.05)]">
        <button
          type="button"
          onclick={() => showToast('Pengaturan akun dibuka')}
          class="flex w-full cursor-pointer items-center justify-between py-3.5 text-left text-sm font-medium text-slate-700"
        >
          <span class="flex items-center gap-3">
            <svg class="h-4.5 w-4.5 text-slate-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9">
              <circle cx="12" cy="12" r="3" />
              <path stroke-linecap="round" d="M19.4 15a1.65 1.65 0 00.33 1.82l.06.06a2 2 0 01-2.83 2.83l-.06-.06a1.65 1.65 0 00-1.82-.33 1.65 1.65 0 00-1 1.51V21a2 2 0 01-4 0v-.09A1.65 1.65 0 009 19.4a1.65 1.65 0 00-1.82.33l-.06.06a2 2 0 01-2.83-2.83l.06-.06a1.65 1.65 0 00.33-1.82 1.65 1.65 0 00-1.51-1H3a2 2 0 010-4h.09A1.65 1.65 0 004.6 9a1.65 1.65 0 00-.33-1.82l-.06-.06a2 2 0 012.83-2.83l.06.06a1.65 1.65 0 001.82.33H9a1.65 1.65 0 001-1.51V3a2 2 0 014 0v.09a1.65 1.65 0 001 1.51 1.65 1.65 0 001.82-.33l.06-.06a2 2 0 012.83 2.83l-.06.06a1.65 1.65 0 00-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 010 4h-.09a1.65 1.65 0 00-1.51 1z" />
            </svg>
            Settings
          </span>
          <span class="text-slate-400">&rsaquo;</span>
        </button>

        <a
          href="/pricing"
          class="flex items-center justify-between py-3.5 text-sm font-medium text-slate-700"
        >
          <span class="flex items-center gap-3">
            <svg class="h-4.5 w-4.5 text-slate-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9">
              <rect x="2" y="5" width="20" height="14" rx="3" />
              <path d="M2 10h20" />
            </svg>
            Plan &amp; Subscription
          </span>
          <span class="text-slate-400">&rsaquo;</span>
        </a>

        <a
          href="/courses"
          class="flex items-center justify-between py-3.5 text-sm font-medium text-slate-700"
        >
          <span class="flex items-center gap-3">
            <svg class="h-4.5 w-4.5 text-slate-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9">
              <circle cx="12" cy="9" r="5" />
              <path stroke-linecap="round" d="M8.5 13.5L7 21l5-2.5L17 21l-1.5-7.5" />
            </svg>
            Badges &amp; Sertifikat
          </span>
          <span class="text-slate-400">&rsaquo;</span>
        </a>

        <a
          href="/saved"
          class="flex items-center justify-between py-3.5 text-sm font-medium text-slate-700"
        >
          <span class="flex items-center gap-3">
            <svg class="h-4.5 w-4.5 text-slate-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9">
              <path stroke-linecap="round" stroke-linejoin="round" d="M6 4h12a1 1 0 011 1v15l-7-4-7 4V5a1 1 0 011-1z" />
            </svg>
            Artikel &amp; Kelas Tersimpan
          </span>
          <span class="text-slate-400">&rsaquo;</span>
        </a>

        <div class="flex items-center justify-between py-3.5 text-sm font-medium text-slate-700">
          <span class="flex items-center gap-3">
            <svg class="h-4.5 w-4.5 text-slate-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9">
              <path stroke-linecap="round" d="M18 8a6 6 0 10-12 0c0 7-3 9-3 9h18s-3-2-3-9M13.73 21a2 2 0 01-3.46 0" />
            </svg>
            Notifikasi Belajar
          </span>
          <button
            type="button"
            role="switch"
            aria-checked={notificationsEnabled}
            aria-label="Toggle notifikasi"
            onclick={() => (notificationsEnabled = !notificationsEnabled)}
            class="relative h-6 w-11 cursor-pointer rounded-full transition {notificationsEnabled
              ? 'bg-[#2E7CF6]'
              : 'bg-slate-200'}"
          >
            <span
              class="block h-5 w-5 rounded-full bg-white shadow-xs transition-transform {notificationsEnabled
                ? 'translate-x-5.5'
                : 'translate-x-0.5'}"
            ></span>
          </button>
        </div>
      </section>

      <!-- Menu Group 2 -->
      <section class="mt-4 divide-y divide-slate-100 rounded-[24px] bg-white px-4 shadow-[0_8px_24px_-8px_rgba(15,23,42,0.05)]">
        <button
          type="button"
          onclick={() => showToast('Preferensi belajar')}
          class="flex w-full cursor-pointer items-center justify-between py-3.5 text-left text-sm font-medium text-slate-700"
        >
          <span class="flex items-center gap-3">
            <svg class="h-4.5 w-4.5 text-slate-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9">
              <path stroke-linecap="round" d="M4 6h16M4 12h16M4 18h16" />
            </svg>
            Preferences
          </span>
          <span class="text-slate-400">&rsaquo;</span>
        </button>

        <button
          type="button"
          onclick={() => showToast('Kebijakan Privasi')}
          class="flex w-full cursor-pointer items-center justify-between py-3.5 text-left text-sm font-medium text-slate-700"
        >
          <span class="flex items-center gap-3">
            <svg class="h-4.5 w-4.5 text-slate-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9">
              <path stroke-linecap="round" stroke-linejoin="round" d="M12 3l7 4v5c0 5-3.5 8.5-7 9-3.5-.5-7-4-7-9V7l7-4z" />
            </svg>
            Privacy Policy
          </span>
          <span class="text-slate-400">&rsaquo;</span>
        </button>

        <button
          type="button"
          onclick={() => showToast('Pusat Bantuan')}
          class="flex w-full cursor-pointer items-center justify-between py-3.5 text-left text-sm font-medium text-slate-700"
        >
          <span class="flex items-center gap-3">
            <svg class="h-4.5 w-4.5 text-slate-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9">
              <circle cx="12" cy="12" r="9" />
              <path stroke-linecap="round" d="M9.5 9.5a2.5 2.5 0 014.9.8c0 1.7-2.4 2.2-2.4 3.7M12 17h.01" />
            </svg>
            Help &amp; Support
          </span>
          <span class="text-slate-400">&rsaquo;</span>
        </button>
      </section>

      <!-- Logout -->
      <button
        type="button"
        onclick={handleLogout}
        class="mt-4 w-full cursor-pointer rounded-[20px] bg-white py-3.5 text-sm font-semibold text-rose-500 shadow-[0_8px_24px_-8px_rgba(15,23,42,0.05)] transition hover:bg-rose-50"
      >
        Keluar dari Akun
      </button>
    {/if}
  </main>
</div>

{#if user}
  <BottomNav />
{/if}
