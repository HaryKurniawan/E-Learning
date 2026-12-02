<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  import CourseListItem from '$lib/components/CourseListItem.svelte';
  import { fetchMe, fetchSaved, toggleSaved } from '$lib/api';
  import type { Article, Course, User } from '$lib/types';

  let user = $state<User | null>(null);
  let checkingAuth = $state(true);
  let articles = $state<Article[]>([]);
  let courses = $state<Course[]>([]);
  let toast = $state('');

  function showToast(msg: string) {
    toast = msg;
    setTimeout(() => {
      if (toast === msg) toast = '';
    }, 2400);
  }

  async function loadAll() {
    const res = await fetchSaved();
    articles = res.articles;
    courses = res.courses;
  }

  onMount(async () => {
    try {
      user = await fetchMe();
      await loadAll();
      checkingAuth = false;
    } catch {
      await goto('/login');
    }
  });

  async function removeArticleSave(article: Article) {
    await toggleSaved('article', article.id);
    articles = articles.filter((a) => a.id !== article.id);
    showToast('Dihapus dari tersimpan');
  }
</script>

<div class="flex min-h-screen justify-center bg-[#E2E9F7] antialiased">
  <main class="min-h-screen w-full max-w-md bg-[#F3F6FC] px-5 pt-6 pb-16 shadow-[0_20px_60px_-15px_rgba(15,23,42,0.1)]">
    {#if checkingAuth || !user}
      <div class="flex h-[70vh] items-center justify-center text-sm font-medium text-slate-400">
        Memuat daftar tersimpan...
      </div>
    {:else}
      <header class="flex items-center justify-between">
        <a
          href="/home"
          aria-label="Kembali"
          class="flex h-10 w-10 items-center justify-center rounded-full bg-white text-slate-800 shadow-sm transition hover:bg-slate-50"
        >
          <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M15 18l-6-6 6-6" />
          </svg>
        </a>
        <h1 class="text-base font-bold text-slate-900">Tersimpan</h1>
        <div class="w-10"></div>
      </header>

      {#if toast}
        <div
          role="status"
          class="fixed bottom-6 left-1/2 z-40 -translate-x-1/2 rounded-full bg-[#13141A] px-5 py-2.5 text-xs font-semibold text-white shadow-xl"
        >
          {toast}
        </div>
      {/if}

      {#if articles.length === 0 && courses.length === 0}
        <div class="mt-10 rounded-[28px] bg-white p-8 text-center shadow-[0_8px_24px_-6px_rgba(15,23,42,0.06)]">
          <p class="text-sm font-bold text-slate-800">Belum ada yang disimpan</p>
          <p class="mt-1 text-xs text-slate-400">
            Klik ikon bookmark pada artikel untuk menyimpannya di sini.
          </p>
          <a
            href="/articles"
            class="mt-5 inline-block rounded-full bg-[#2E7CF6] px-5 py-2.5 text-xs font-semibold text-white"
          >
            Lihat Artikel
          </a>
        </div>
      {:else}
        {#if articles.length > 0}
          <section class="mt-6">
            <h2 class="mb-3 text-sm font-bold text-slate-900">Artikel Tersimpan</h2>
            <div class="space-y-3">
              {#each articles as article (article.id)}
                <article class="flex items-start justify-between gap-3 rounded-[26px] bg-white p-4 shadow-[0_8px_24px_-6px_rgba(15,23,42,0.06)]">
                  <div class="min-w-0">
                    <span class="rounded-full bg-[#EEF3FF] px-3 py-1 text-[11px] font-semibold text-[#2E7CF6]">
                      {article.category}
                    </span>
                    <h3 class="mt-2 text-sm font-bold text-slate-900">{article.title}</h3>
                    <p class="mt-1 text-xs text-slate-400">
                      {article.author} • {article.read_time}
                    </p>
                  </div>
                  <button
                    type="button"
                    aria-label="Hapus simpanan"
                    onclick={() => removeArticleSave(article)}
                    class="flex h-9 w-9 shrink-0 cursor-pointer items-center justify-center rounded-full bg-[#2E7CF6] text-white"
                  >
                    <svg class="h-4 w-4" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="2">
                      <path
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        d="M6 4h12a1 1 0 011 1v15l-7-4-7 4V5a1 1 0 011-1z"
                      />
                    </svg>
                  </button>
                </article>
              {/each}
            </div>
          </section>
        {/if}

        {#if courses.length > 0}
          <section class="mt-6">
            <h2 class="mb-3 text-sm font-bold text-slate-900">Kelas Tersimpan</h2>
            <div class="space-y-3">
              {#each courses as course (course.id)}
                <CourseListItem {course} onOpen={() => goto('/courses')} />
              {/each}
            </div>
          </section>
        {/if}
      {/if}
    {/if}
  </main>
</div>
