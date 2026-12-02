<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  import BottomNav from '$lib/components/BottomNav.svelte';
  import CourseDetailModal from '$lib/components/CourseDetailModal.svelte';
  import CourseFormModal from '$lib/components/CourseFormModal.svelte';
  import CourseListItem from '$lib/components/CourseListItem.svelte';
  import {
    ApiError,
    createCourse,
    deleteCourse,
    fetchCourses,
    fetchMe,
    updateCourse,
  } from '$lib/api';
  import { CATEGORIES } from '$lib/constants';
  import type {
    Course,
    CourseCategory,
    CoursePayload,
    CourseProgress,
    User,
  } from '$lib/types';

  let user = $state<User | null>(null);
  let checkingAuth = $state(true);

  let courses = $state<Course[]>([]);
  let loading = $state(false);
  let submitting = $state(false);
  let error = $state('');
  let toast = $state('');

  let activeCategory = $state<CourseCategory | 'All'>('All');
  let searchQuery = $state('');

  let selectedCourse = $state<Course | null>(null);
  let showFormModal = $state(false);
  let editingCourse = $state<Course | null>(null);

  const canCreateCourse = $derived(
    user?.role === 'admin' || user?.role === 'instructor',
  );

  function canManageCourse(course: Course): boolean {
    if (!user) return false;
    return user.role === 'admin' || (user.role === 'instructor' && course.user_id === user.id);
  }

  function showToast(msg: string) {
    toast = msg;
    setTimeout(() => {
      if (toast === msg) toast = '';
    }, 2600);
  }

  async function initPage() {
    checkingAuth = true;
    try {
      user = await fetchMe();
      checkingAuth = false;
      await loadCourses();
    } catch {
      await goto('/login');
    }
  }

  async function loadCourses() {
    if (!user) return;
    loading = true;
    error = '';
    try {
      courses = await fetchCourses({ category: activeCategory, q: searchQuery });
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) {
        await goto('/login');
        return;
      }
      error = err instanceof Error ? err.message : 'Gagal memuat daftar kelas';
    } finally {
      loading = false;
    }
  }

  function openCreateModal() {
    editingCourse = null;
    showFormModal = true;
  }

  function openEditModal(course: Course) {
    selectedCourse = null;
    editingCourse = course;
    showFormModal = true;
  }

  async function handleSaveCourse(payload: CoursePayload) {
    submitting = true;
    error = '';
    try {
      if (editingCourse) {
        await updateCourse(editingCourse.id, payload);
        showToast('Kelas berhasil diperbarui');
      } else {
        await createCourse(payload);
        showToast('Kelas baru berhasil ditambahkan');
      }
      showFormModal = false;
      editingCourse = null;
      await loadCourses();
    } catch (err) {
      error = err instanceof Error ? err.message : 'Gagal menyimpan kelas';
    } finally {
      submitting = false;
    }
  }

  async function handleUpdateProgress(course: Course, progress: CourseProgress) {
    error = '';
    try {
      const updated = await updateCourse(course.id, { progress });
      if (selectedCourse?.id === updated.id) selectedCourse = updated;
      showToast('Progres belajar diperbarui');
      await loadCourses();
    } catch (err) {
      error = err instanceof Error ? err.message : 'Gagal memperbarui progres';
    }
  }

  async function handleDeleteCourse(course: Course) {
    error = '';
    try {
      await deleteCourse(course.id);
      selectedCourse = null;
      showToast('Kelas dihapus');
      await loadCourses();
    } catch (err) {
      error = err instanceof Error ? err.message : 'Gagal menghapus kelas';
    }
  }

  onMount(initPage);
</script>

<div class="flex min-h-screen justify-center bg-[#E2E9F7] antialiased">
  <main class="min-h-screen w-full max-w-md bg-[#F3F6FC] px-5 pt-6 pb-28 shadow-[0_20px_60px_-15px_rgba(15,23,42,0.1)]">
    {#if checkingAuth || !user}
      <div class="flex h-[70vh] items-center justify-center text-sm font-medium text-slate-400">
        Memuat katalog kelas...
      </div>
    {:else}
      <header class="flex items-center justify-between">
        <div>
          <h1 class="text-xl font-bold text-slate-900">Semua Kelas</h1>
          <p class="text-xs text-slate-400">{courses.length} kelas tersedia</p>
        </div>

        {#if canCreateCourse}
          <button
            type="button"
            onclick={openCreateModal}
            class="cursor-pointer rounded-full bg-[#2E7CF6] px-4 py-2 text-xs font-semibold text-white shadow-[0_8px_20px_-6px_rgba(46,124,246,0.42)] transition hover:bg-[#1E68E6]"
          >
            + Tambah Kelas
          </button>
        {/if}
      </header>

      {#if toast}
        <div
          role="status"
          class="fixed bottom-24 left-1/2 z-40 -translate-x-1/2 rounded-full bg-[#13141A] px-5 py-2.5 text-xs font-semibold text-white shadow-xl"
        >
          {toast}
        </div>
      {/if}

      {#if error}
        <div
          role="alert"
          class="mt-4 rounded-2xl bg-rose-50 px-4 py-3 text-xs font-medium text-rose-600"
        >
          {error}
        </div>
      {/if}

      <div class="mt-5 flex items-center gap-2.5 rounded-full bg-white px-4 py-3 shadow-[0_6px_22px_-6px_rgba(15,23,42,0.07)]">
        <svg class="h-4 w-4 shrink-0 text-slate-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <circle cx="11" cy="11" r="8" />
          <path stroke-linecap="round" d="M21 21l-4.35-4.35" />
        </svg>
        <input
          type="search"
          bind:value={searchQuery}
          oninput={loadCourses}
          placeholder="Cari kelas di katalog..."
          class="w-full bg-transparent text-sm text-slate-800 placeholder-slate-400 outline-none"
        />
      </div>

      <div class="-mx-5 mt-3 flex gap-2 overflow-x-auto px-5 pt-1 pb-4 no-scrollbar">
        {#each CATEGORIES as cat}
          <button
            type="button"
            onclick={() => {
              activeCategory = cat;
              loadCourses();
            }}
            class="shrink-0 cursor-pointer rounded-full px-5 py-2 text-xs font-semibold transition {activeCategory ===
            cat
              ? 'bg-[#2E7CF6] text-white shadow-[0_8px_18px_-6px_rgba(46,124,246,0.42)]'
              : 'bg-white text-slate-600 shadow-[0_4px_14px_-4px_rgba(15,23,42,0.05)] hover:bg-slate-50'}"
          >
            {cat}
          </button>
        {/each}
      </div>

      <section class="mt-4 space-y-3">
        {#if loading}
          <div class="rounded-[26px] bg-white p-8 text-center text-sm text-slate-400">
            Memuat kelas...
          </div>
        {:else if courses.length === 0}
          <div class="rounded-[26px] bg-white p-8 text-center text-sm text-slate-400">
            Tidak ada kelas yang cocok.
          </div>
        {:else}
          {#each courses as course (course.id)}
            <CourseListItem {course} onOpen={(c) => (selectedCourse = c)} />
          {/each}
        {/if}
      </section>
    {/if}
  </main>
</div>

{#if user && !selectedCourse && !showFormModal}
  <BottomNav />
{/if}

{#if selectedCourse}
  <CourseDetailModal
    course={selectedCourse}
    canManage={canManageCourse(selectedCourse)}
    onClose={() => (selectedCourse = null)}
    onEdit={openEditModal}
    onDelete={handleDeleteCourse}
    onUpdateProgress={handleUpdateProgress}
  />
{/if}

{#if showFormModal}
  <CourseFormModal
    {editingCourse}
    {submitting}
    onSave={handleSaveCourse}
    onClose={() => {
      showFormModal = false;
      editingCourse = null;
    }}
  />
{/if}
