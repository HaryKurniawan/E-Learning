<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/stores';
  import { onMount } from 'svelte';
  import {
    ApiError,
    deleteArticle,
    fetchArticle,
    fetchMe,
    toggleSaved,
  } from '$lib/api';
  import { formatRelativeTime, getInitials } from '$lib/constants';
  import type { Article, User } from '$lib/types';

  let user = $state<User | null>(null);
  let article = $state<Article | null>(null);
  let loading = $state(true);
  let error = $state('');
  let toast = $state('');

  const canDelete = $derived(
    Boolean(
      user &&
        article &&
        (user.role === 'admin' || (user.role === 'instructor' && article.user_id === user.id)),
    ),
  );

  const paragraphs = $derived(
    article
      ? article.content
          .split(/\n\s*\n/)
          .map((p) => p.trim())
          .filter(Boolean)
      : [],
  );

  function showToast(msg: string) {
    toast = msg;
    setTimeout(() => {
      if (toast === msg) toast = '';
    }, 2400);
  }

  onMount(async () => {
    const id = Number($page.params.id);
    if (!id) {
      await goto('/articles');
      return;
    }

    try {
      user = await fetchMe();
      article = await fetchArticle(id);
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) {
        await goto('/login');
        return;
      }
      error = err instanceof Error ? err.message : 'Artikel tidak ditemukan';
    } finally {
      loading = false;
    }
  });

  async function handleToggleSave() {
    if (!article) return;
    try {
      const res = await toggleSaved('article', article.id);
      article = { ...article, is_saved: res.saved };
      showToast(res.saved ? 'Artikel disimpan' : 'Dihapus dari tersimpan');
    } catch (err) {
      error = err instanceof Error ? err.message : 'Gagal menyimpan artikel';
    }
  }

  async function handleDelete() {
    if (!article) return;
    try {
      await deleteArticle(article.id);
      await goto('/articles');
    } catch (err) {
      error = err instanceof Error ? err.message : 'Gagal menghapus artikel';
    }
  }
</script>

<div class="flex min-h-screen justify-center bg-[#E2E9F7] antialiased">
  <div class="flex min-h-screen w-full max-w-md flex-col bg-[#F3F6FC] shadow-[0_20px_60px_-15px_rgba(15,23,42,0.1)]">
    <!-- Top Nav Bar -->
    <header class="flex items-center justify-between px-5 pt-6 pb-4">
      <a
        href="/articles"
        aria-label="Kembali ke artikel"
        class="flex h-10 w-10 items-center justify-center rounded-full bg-white text-slate-800 shadow-[0_4px_14px_rgba(15,23,42,0.05)] transition hover:bg-slate-50"
      >
        <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
          <path stroke-linecap="round" stroke-linejoin="round" d="M15 18l-6-6 6-6" />
        </svg>
      </a>

      {#if article}
        <span class="rounded-full bg-[#EEF3FF] px-3.5 py-1.5 text-xs font-semibold text-[#2E7CF6]">
          {article.category}
        </span>

        <button
          type="button"
          aria-label={article.is_saved ? 'Hapus dari tersimpan' : 'Simpan artikel'}
          onclick={handleToggleSave}
          class="flex h-10 w-10 cursor-pointer items-center justify-center rounded-full shadow-[0_4px_14px_rgba(15,23,42,0.05)] transition {article.is_saved
            ? 'bg-[#2E7CF6] text-white'
            : 'bg-white text-[#2E7CF6] hover:bg-[#EEF3FF]'}"
        >
          <svg
            class="h-4 w-4"
            viewBox="0 0 24 24"
            fill={article.is_saved ? 'currentColor' : 'none'}
            stroke="currentColor"
            stroke-width="2"
          >
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              d="M6 4h12a1 1 0 011 1v15l-7-4-7 4V5a1 1 0 011-1z"
            />
          </svg>
        </button>
      {:else}
        <div class="w-10"></div>
      {/if}
    </header>

    {#if toast}
      <div
        role="status"
        class="fixed bottom-6 left-1/2 z-50 -translate-x-1/2 rounded-full bg-[#13141A] px-5 py-2.5 text-xs font-semibold text-white shadow-xl"
      >
        {toast}
      </div>
    {/if}

    {#if loading}
      <div class="flex flex-1 items-center justify-center text-sm font-medium text-slate-400">
        Memuat artikel...
      </div>
    {:else if error || !article}
      <div class="px-5 pt-10 text-center">
        <div class="rounded-[28px] bg-white p-7 shadow-sm">
          <p class="text-sm font-semibold text-rose-600">{error || 'Artikel tidak ditemukan'}</p>
          <a
            href="/articles"
            class="mt-4 inline-block rounded-full bg-[#2E7CF6] px-5 py-2.5 text-xs font-semibold text-white"
          >
            Kembali ke Artikel
          </a>
        </div>
      </div>
    {:else}
      <!-- Hero Title & Author -->
      <div class="px-6 pt-2 pb-6">
        <h1 class="text-[22px] font-bold leading-[1.32] tracking-tight text-slate-900">
          {article.title}
        </h1>

        <div class="mt-4 flex items-center justify-between">
          <div class="flex items-center gap-2.5">
            <div
              class="flex h-9 w-9 items-center justify-center rounded-full bg-gradient-to-b from-[#49A5FF] via-[#2264EA] to-[#1342C7] text-xs font-bold text-white"
            >
              {getInitials(article.author)}
            </div>
            <div>
              <p class="text-xs font-semibold text-slate-800">{article.author}</p>
              <p class="text-[11px] text-slate-400">{formatRelativeTime(article.created_at)}</p>
            </div>
          </div>

          <span class="rounded-full bg-white px-3 py-1 text-[11px] font-medium text-slate-500 shadow-2xs">
            {article.read_time}
          </span>
        </div>
      </div>

      <!-- Clean White Reading Sheet -->
      <article
        class="flex-1 rounded-t-[32px] bg-white px-6 pt-7 pb-14 shadow-[0_-10px_30px_-10px_rgba(15,23,42,0.06)]"
      >
        <div class="mx-auto mb-6 h-1 w-10 rounded-full bg-slate-200"></div>

        <div class="space-y-4 text-[15px] leading-[1.85] text-slate-600">
          {#each paragraphs as paragraph}
            <p>{paragraph}</p>
          {/each}
        </div>

        {#if canDelete}
          <div class="mt-10 border-t border-slate-100 pt-6">
            <button
              type="button"
              onclick={handleDelete}
              class="w-full cursor-pointer rounded-full bg-rose-50 py-3 text-xs font-semibold text-rose-600 transition hover:bg-rose-500 hover:text-white"
            >
              Hapus Artikel
            </button>
          </div>
        {/if}
      </article>
    {/if}
  </div>
</div>
