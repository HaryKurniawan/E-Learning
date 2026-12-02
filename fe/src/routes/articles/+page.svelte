<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  import BottomNav from '$lib/components/BottomNav.svelte';
  import {
    ApiError,
    createArticle,
    fetchArticles,
    fetchMe,
    toggleSaved,
  } from '$lib/api';
  import { CATEGORIES } from '$lib/constants';
  import type { Article, CourseCategory, User } from '$lib/types';

  let user = $state<User | null>(null);
  let checkingAuth = $state(true);
  let articles = $state<Article[]>([]);
  let loading = $state(false);
  let toast = $state('');
  let error = $state('');

  let searchQuery = $state('');
  let activeCategory = $state<CourseCategory | 'All'>('All');

  const filteredArticles = $derived.by(() => {
    const q = searchQuery.trim().toLowerCase();
    return articles.filter((a) => {
      const matchCat = activeCategory === 'All' || a.category === activeCategory;
      const matchQ =
        !q ||
        a.title.toLowerCase().includes(q) ||
        a.content.toLowerCase().includes(q) ||
        a.author.toLowerCase().includes(q);
      return matchCat && matchQ;
    });
  });

  let showAddModal = $state(false);
  let title = $state('');
  let category = $state('Design');
  let readTime = $state('4 min read');
  let content = $state('');
  let submitting = $state(false);

  const canCreate = $derived(
    user?.role === 'admin' || user?.role === 'instructor',
  );

  const posterThemes: Record<string, string> = {
    Design: 'from-[#60B4FF] via-[#2E7CF6] to-[#1342C7]',
    Development: 'from-[#4CB8FF] via-[#2264EA] to-[#0F339E]',
    Marketing: 'from-[#74C7FF] via-[#3A8BFF] to-[#1D54D8]',
    Data: 'from-[#52AEFF] via-[#1E56DC] to-[#1342C7]',
  };

  function getPosterTheme(cat: string): string {
    return posterThemes[cat] || posterThemes.Design;
  }

  function showToast(msg: string) {
    toast = msg;
    setTimeout(() => {
      if (toast === msg) toast = '';
    }, 2400);
  }

  onMount(async () => {
    try {
      user = await fetchMe();
      checkingAuth = false;
      await loadArticles();
    } catch {
      await goto('/login');
    }
  });

  async function loadArticles() {
    loading = true;
    try {
      articles = await fetchArticles();
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) {
        await goto('/login');
        return;
      }
      error = err instanceof Error ? err.message : 'Gagal memuat artikel';
    } finally {
      loading = false;
    }
  }

  async function handleToggleSave(article: Article, e: Event) {
    e.stopPropagation();
    try {
      const res = await toggleSaved('article', article.id);
      articles = articles.map((a) =>
        a.id === article.id ? { ...a, is_saved: res.saved } : a,
      );
      showToast(res.saved ? 'Artikel disimpan' : 'Dihapus dari tersimpan');
    } catch (err) {
      error = err instanceof Error ? err.message : 'Gagal menyimpan artikel';
    }
  }

  async function handleCreateArticle(e: SubmitEvent) {
    e.preventDefault();
    submitting = true;
    error = '';
    try {
      await createArticle({
        title: title.trim(),
        category,
        read_time: readTime.trim(),
        content: content.trim(),
      });
      title = '';
      content = '';
      showAddModal = false;
      showToast('Artikel ditambahkan');
      await loadArticles();
    } catch (err) {
      error = err instanceof Error ? err.message : 'Gagal menambahkan artikel';
    } finally {
      submitting = false;
    }
  }
</script>

<div class="flex min-h-screen justify-center bg-[#E2E9F7] antialiased">
  <div class="relative min-h-screen w-full max-w-md bg-white shadow-[0_20px_60px_-15px_rgba(15,23,42,0.1)]">
    {#if checkingAuth || !user}
      <div class="flex h-[70vh] items-center justify-center text-sm font-medium text-slate-400">
        Memuat artikel...
      </div>
    {:else}
      <!-- Sticky Top Poster -->
      <header
        class="sticky top-0 z-0 h-56 overflow-hidden bg-gradient-to-b from-[#CBE4FF] via-[#DCEEFF] to-[#EDF5FF] px-5 pt-6"
      >
        <div class="pointer-events-none absolute top-14 -right-6 h-16 w-28 rounded-full bg-white/70 blur-[1px]"></div>
        <div class="pointer-events-none absolute bottom-10 -left-8 h-12 w-24 rounded-full bg-white/60 blur-[1px]"></div>
        <svg
          class="pointer-events-none absolute top-5 right-24 h-10 w-16 text-[#2E7CF6]/40"
          viewBox="0 0 64 40"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
        >
          <path stroke-linecap="round" d="M6 14c3-3 6-3 8 0 2-3 5-3 8 0" />
          <path stroke-linecap="round" d="M26 8c2-2 4-2 6 0 2-2 4-2 6 0" />
          <path stroke-linecap="round" d="M18 24c2.5-2.5 5-2.5 7 0 2-2.5 4.5-2.5 7 0" />
        </svg>

        <div class="relative z-10 flex items-start justify-between">
          <h1 class="pt-4 text-[26px] font-bold leading-[1.2] tracking-tight text-slate-900">
            Explore Your<br />Learning Story.
          </h1>

          <div class="flex items-center gap-2">
            {#if canCreate}
              <button
                type="button"
                aria-label="Tambah artikel"
                onclick={() => (showAddModal = true)}
                class="flex h-10 w-10 cursor-pointer items-center justify-center rounded-full bg-[#2E7CF6] text-white shadow-[0_6px_16px_-4px_rgba(46,124,246,0.45)] transition hover:bg-[#1E68E6]"
              >
                <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
                  <path stroke-linecap="round" stroke-linejoin="round" d="M12 5v14M5 12h14" />
                </svg>
              </button>
            {/if}

            <a
              href="/saved"
              aria-label="Artikel tersimpan"
              class="flex h-10 w-10 items-center justify-center rounded-full bg-white/90 text-[#2E7CF6] shadow-sm transition hover:bg-white"
            >
              <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  d="M6 4h12a1 1 0 011 1v15l-7-4-7 4V5a1 1 0 011-1z"
                />
              </svg>
            </a>
          </div>
        </div>
      </header>

      <!-- Curved White Sheet -->
      <main
        class="relative z-10 -mt-7 min-h-[calc(100vh-11rem)] rounded-t-[32px] bg-white px-5 pt-3 pb-28 shadow-[0_-12px_32px_-12px_rgba(15,23,42,0.1)]"
      >
        <div class="mx-auto mb-5 h-1 w-10 rounded-full bg-slate-200"></div>

        {#if toast}
          <div
            role="status"
            class="fixed bottom-20 left-1/2 z-40 -translate-x-1/2 rounded-full bg-[#13141A] px-5 py-2.5 text-xs font-semibold text-white shadow-xl"
          >
            {toast}
          </div>
        {/if}

        {#if error}
          <div
            role="alert"
            class="mb-4 rounded-2xl bg-rose-50 px-4 py-3 text-xs font-medium text-rose-600"
          >
            {error}
          </div>
        {/if}

        {#if loading}
          <div class="py-12 text-center text-sm text-slate-400">Memuat artikel...</div>
        {:else}
          <!-- Search & Category Filter (sticks neatly at top on scroll) -->
          <div
            class="sticky top-0 z-20 -mx-5 mb-4 space-y-3 border-b border-slate-100/80 bg-white/95 px-5 pt-2 pb-3 backdrop-blur-md"
          >
            <div class="flex items-center gap-2.5 rounded-full border border-slate-200/80 bg-[#F8FAFF] px-4 py-2.5">
              <svg class="h-4 w-4 shrink-0 text-slate-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <circle cx="11" cy="11" r="8" />
                <path stroke-linecap="round" d="M21 21l-4.35-4.35" />
              </svg>
              <input
                type="search"
                bind:value={searchQuery}
                placeholder="Cari artikel..."
                class="w-full bg-transparent text-sm text-slate-800 placeholder-slate-400 outline-none"
              />
            </div>

            <div class="-mx-5 flex gap-2 overflow-x-auto px-5 py-0.5 no-scrollbar">
              {#each CATEGORIES as cat}
                <button
                  type="button"
                  onclick={() => (activeCategory = cat)}
                  class="shrink-0 cursor-pointer rounded-full px-4 py-1.5 text-xs font-semibold transition {activeCategory ===
                  cat
                    ? 'bg-[#2E7CF6] text-white'
                    : 'border border-slate-200/80 bg-white text-slate-600 hover:border-slate-300'}"
                >
                  {cat}
                </button>
              {/each}
            </div>
          </div>

          {#if filteredArticles.length === 0}
            <div class="rounded-2xl border border-slate-200/80 p-8 text-center text-sm text-slate-400">
              Tidak ada artikel yang cocok.
            </div>
          {:else}
            {#if activeCategory === 'All' && !searchQuery.trim()}
              <!-- Recommended Carousel -->
              <section>
                <div class="mb-2 flex items-center justify-between">
                  <h2 class="text-base font-bold text-slate-900">Recommended</h2>
                  <a href="/saved" class="text-xs font-medium text-slate-400 hover:text-[#2E7CF6]">
                    Tersimpan &rsaquo;
                  </a>
                </div>

                <div class="-mx-5 flex snap-x scroll-pl-5 gap-3.5 overflow-x-auto px-5 pt-1 pb-6 no-scrollbar">
                  {#each articles.slice(0, 3) as article (article.id)}
                    <div
                      role="button"
                      tabindex="0"
                      onclick={() => goto(`/articles/${article.id}`)}
                      onkeydown={(e) => e.key === 'Enter' && goto(`/articles/${article.id}`)}
                      class="relative flex h-[220px] w-[210px] shrink-0 cursor-pointer snap-start flex-col justify-between overflow-hidden rounded-[24px] bg-gradient-to-b p-3.5 text-left shadow-[0_10px_24px_-10px_rgba(34,100,234,0.22)] transition active:scale-[0.98] {getPosterTheme(
                        article.category,
                      )}"
                    >
                      <div class="flex items-center justify-between">
                        <span class="rounded-full bg-white/20 px-2.5 py-1 text-[10px] font-semibold text-white backdrop-blur-xs">
                          {article.category}
                        </span>

                        <button
                          type="button"
                          aria-label={article.is_saved ? 'Hapus simpanan' : 'Simpan artikel'}
                          onclick={(e) => handleToggleSave(article, e)}
                          class="flex h-8 w-8 cursor-pointer items-center justify-center rounded-full bg-white/95 text-[#2E7CF6] transition hover:bg-white"
                        >
                          <svg
                            class="h-3.5 w-3.5"
                            viewBox="0 0 24 24"
                            fill={article.is_saved ? 'currentColor' : 'none'}
                            stroke="currentColor"
                            stroke-width="2.2"
                          >
                            <path
                              stroke-linecap="round"
                              stroke-linejoin="round"
                              d="M6 4h12a1 1 0 011 1v15l-7-4-7 4V5a1 1 0 011-1z"
                            />
                          </svg>
                        </button>
                      </div>

                      <div class="rounded-[18px] bg-white/95 p-3">
                        <h3 class="line-clamp-2 text-sm font-bold leading-snug text-slate-900">
                          {article.title}
                        </h3>
                        <p class="mt-1 truncate text-[11px] font-medium text-slate-400">
                          {article.author} • {article.read_time}
                        </p>
                      </div>
                    </div>
                  {/each}
                </div>
              </section>
            {/if}

            <!-- Clean Vertical Article List -->
            <section class="mt-1">
              <div class="mb-3 flex items-center justify-between">
                <h2 class="text-base font-bold text-slate-900">Semua Artikel</h2>
                <span class="text-xs font-medium text-slate-400">{filteredArticles.length} artikel</span>
              </div>

              <div class="space-y-2.5">
                {#each filteredArticles as article (article.id)}
                  <a
                    href="/articles/{article.id}"
                    class="flex items-center gap-3.5 rounded-2xl border border-slate-200/80 bg-transparent p-3.5 transition hover:border-slate-300"
                  >
                    <div
                      class="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl bg-[#EEF3FF] text-xs font-bold text-[#2E7CF6]"
                    >
                      {article.category.slice(0, 2).toUpperCase()}
                    </div>

                    <div class="min-w-0 flex-1">
                      <h3 class="truncate text-sm font-semibold text-slate-900">{article.title}</h3>
                      <p class="mt-0.5 line-clamp-1 text-xs text-slate-500">
                        {article.content}
                      </p>
                      <p class="mt-1 truncate text-[11px] text-slate-400">
                        {article.category} • {article.read_time}
                      </p>
                    </div>

                    <span class="text-sm text-slate-300">&rsaquo;</span>
                  </a>
                {/each}
              </div>
            </section>
          {/if}
        {/if}
      </main>
    {/if}
  </div>
</div>

{#if user && !showAddModal}
  <BottomNav />
{/if}

{#if showAddModal}
  <div class="fixed inset-0 z-50 flex items-end justify-center bg-slate-900/40 backdrop-blur-xs sm:items-center">
    <div class="w-full max-w-md rounded-t-[32px] bg-white p-6 shadow-2xl sm:rounded-[32px]">
      <div class="mb-4 flex items-center justify-between">
        <h2 class="text-lg font-bold text-slate-900">Tulis Artikel Baru</h2>
        <button
          type="button"
          onclick={() => (showAddModal = false)}
          class="flex h-9 w-9 cursor-pointer items-center justify-center rounded-full bg-[#F3F6FC] text-slate-600"
        >
          &times;
        </button>
      </div>

      <form onsubmit={handleCreateArticle} class="space-y-3.5">
        <input
          type="text"
          bind:value={title}
          placeholder="Judul artikel"
          required
          class="w-full rounded-2xl bg-[#F3F6FC] px-4 py-3 text-sm text-slate-900 outline-none"
        />
        <div class="grid grid-cols-2 gap-3">
          <select
            bind:value={category}
            class="rounded-2xl bg-[#F3F6FC] px-3 py-3 text-xs font-medium text-slate-800 outline-none"
          >
            <option value="Design">Design</option>
            <option value="Development">Development</option>
            <option value="Marketing">Marketing</option>
            <option value="Data">Data</option>
          </select>
          <input
            type="text"
            bind:value={readTime}
            placeholder="4 min read"
            class="rounded-2xl bg-[#F3F6FC] px-4 py-3 text-sm text-slate-900 outline-none"
          />
        </div>
        <textarea
          rows={4}
          bind:value={content}
          placeholder="Isi artikel..."
          required
          class="w-full rounded-2xl bg-[#F3F6FC] px-4 py-3 text-sm text-slate-900 outline-none"
        ></textarea>
        <button
          type="submit"
          disabled={submitting}
          class="w-full cursor-pointer rounded-full bg-[#2E7CF6] py-3.5 text-sm font-semibold text-white transition hover:bg-[#1E68E6]"
        >
          {submitting ? 'Menyimpan...' : 'Publikasikan'}
        </button>
      </form>
    </div>
  </div>
{/if}
