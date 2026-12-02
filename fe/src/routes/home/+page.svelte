<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  import BottomNav from '$lib/components/BottomNav.svelte';
  import CalendarDrawer from '$lib/components/CalendarDrawer.svelte';
  import CourseCardFeatured from '$lib/components/CourseCardFeatured.svelte';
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
  import { CATEGORIES, ROLE_LABELS, getInitials } from '$lib/constants';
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
  let showCalendar = $state(false);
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

  async function seedSampleCourses() {
    submitting = true;
    try {
      await createCourse({
        title: 'Lead Product Design',
        instructor: 'Dribbble',
        category: 'Design',
        level: 'Intermediate',
        duration: '6h 20m',
        progress: 'in_progress',
        description:
          'Pelajari cara merancang produk digital dari riset pengguna, wireframe, hingga design system yang scalable.',
        syllabus:
          'Riset Pengguna & Persona\nInformation Architecture\nDesign System & Komponen\nPrototyping Interaktif',
      });
      await createCourse({
        title: 'Full Stack Rust & SvelteKit',
        instructor: 'Google Dev',
        category: 'Development',
        level: 'Beginner',
        duration: '8h 15m',
        progress: 'not_started',
        description:
          'Bangun aplikasi web modern menggunakan Axum, SeaORM, PostgreSQL, dan SvelteKit TypeScript.',
        syllabus:
          'REST API dengan Axum\nORM & PostgreSQL dengan SeaORM\nAutentikasi JWT HttpOnly Cookies\nUI Mobile dengan SvelteKit & Tailwind',
      });
      await createCourse({
        title: 'UI / UX Fundamentals',
        instructor: 'Studio Lab',
        category: 'Design',
        level: 'Beginner',
        duration: '4h 10m',
        progress: 'completed',
        description:
          'Dasar-dasar tipografi, hierarki visual, warna, dan tata letak untuk antarmuka mobile modern.',
        syllabus: 'Prinsip Hierarki Visual\nTipografi & Grid Mobile\nMicro-interaction',
      });
      showToast('3 kelas contoh ditambahkan');
      await loadCourses();
    } catch (err) {
      error = err instanceof Error ? err.message : 'Gagal menambahkan contoh kelas';
    } finally {
      submitting = false;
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
        const updated = await updateCourse(editingCourse.id, payload);
        showToast('Kelas berhasil diperbarui');
        if (selectedCourse?.id === updated.id) selectedCourse = updated;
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

  async function handleQuickStart(course: Course) {
    const next: CourseProgress =
      course.progress === 'not_started'
        ? 'in_progress'
        : course.progress === 'in_progress'
          ? 'completed'
          : 'in_progress';
    await handleUpdateProgress(course, next);
  }

  async function handleUpdateProgress(course: Course, progress: CourseProgress) {
    error = '';
    try {
      const updated = await updateCourse(course.id, { progress });
      if (selectedCourse?.id === updated.id) {
        selectedCourse = updated;
      }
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

  function selectCategory(cat: CourseCategory | 'All') {
    activeCategory = cat;
    loadCourses();
  }

  onMount(initPage);
</script>

<div class="flex min-h-screen justify-center bg-[#E2E9F7] antialiased">
  <main class="min-h-screen w-full max-w-md bg-[#F3F6FC] px-5 pt-6 pb-28 shadow-[0_20px_60px_-15px_rgba(15,23,42,0.1)]">
    {#if checkingAuth || !user}
      <div class="flex h-[70vh] items-center justify-center text-sm font-medium text-slate-400">
        Memuat kelas...
      </div>
    {:else}
      <!-- Top Header -->
      <header class="flex items-center justify-between gap-3">
        <div class="flex min-w-0 items-center gap-3">
          <div
            class="flex h-11 w-11 shrink-0 items-center justify-center rounded-full bg-gradient-to-b from-[#49A5FF] via-[#2264EA] to-[#1342C7] text-sm font-bold text-white shadow-sm"
          >
            {getInitials(user.name)}
          </div>
          <div class="min-w-0">
            <p class="text-xs font-medium text-slate-400">{ROLE_LABELS[user.role]}</p>
            <h1 class="truncate text-base font-bold text-slate-900">{user.name}</h1>
          </div>
        </div>

        <div class="flex items-center gap-2">
          {#if canCreateCourse}
            <button
              type="button"
              aria-label="Tambah kelas"
              onclick={openCreateModal}
              class="flex h-11 w-11 cursor-pointer items-center justify-center rounded-full bg-white text-slate-800 shadow-[0_4px_14px_rgba(15,23,42,0.05)] transition hover:bg-slate-50"
            >
              <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
                <path stroke-linecap="round" stroke-linejoin="round" d="M12 5v14M5 12h14" />
              </svg>
            </button>
          {/if}

          <button
            type="button"
            aria-label="Buka kalender dan deadline"
            onclick={() => (showCalendar = true)}
            class="relative flex h-11 w-11 cursor-pointer items-center justify-center rounded-full bg-white text-[#2E7CF6] shadow-[0_4px_14px_rgba(15,23,42,0.05)] transition hover:bg-[#EEF3FF]"
          >
            <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <rect x="3" y="4" width="18" height="17" rx="3" />
              <path stroke-linecap="round" d="M8 2v4M16 2v4M3 10h18" />
            </svg>
            {#if courses.length > 0}
              <span class="absolute top-2.5 right-2.5 h-2 w-2 rounded-full bg-[#2E7CF6] ring-2 ring-white"></span>
            {/if}
          </button>
        </div>
      </header>

      {#if toast}
        <div
          role="status"
          class="fixed bottom-6 left-1/2 z-40 -translate-x-1/2 rounded-full bg-[#13141A] px-5 py-2.5 text-xs font-semibold text-white shadow-xl"
        >
          {toast}
        </div>
      {/if}

      {#if error}
        <div
          role="alert"
          class="mt-4 flex items-center justify-between rounded-2xl bg-rose-50 px-4 py-3 text-xs font-medium text-rose-600"
        >
          <span>{error}</span>
          <button type="button" onclick={() => (error = '')} class="ml-3 cursor-pointer text-base">
            &times;
          </button>
        </div>
      {/if}

      <!-- Search + Filter -->
      <div class="mt-5 flex items-center gap-2.5">
        <div class="flex flex-1 items-center gap-2.5 rounded-full bg-white px-4 py-3 shadow-[0_4px_14px_rgba(15,23,42,0.04)]">
          <svg class="h-4 w-4 shrink-0 text-slate-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <circle cx="11" cy="11" r="8" />
            <path stroke-linecap="round" d="M21 21l-4.35-4.35" />
          </svg>
          <input
            type="search"
            bind:value={searchQuery}
            oninput={loadCourses}
            placeholder="Cari kelas atau mentor.."
            class="w-full bg-transparent text-sm text-slate-800 placeholder-slate-400 outline-none"
          />
        </div>

        <button
          type="button"
          aria-label="Reset filter"
          onclick={() => {
            searchQuery = '';
            activeCategory = 'All';
            loadCourses();
          }}
          class="flex h-11 w-11 shrink-0 cursor-pointer items-center justify-center rounded-full bg-white text-slate-700 shadow-[0_4px_14px_rgba(15,23,42,0.04)] transition hover:bg-slate-50"
        >
          <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" d="M4 7h16M7 12h10M10 17h4" />
          </svg>
        </button>
      </div>

      <!-- Category Pills -->
      <div class="-mx-5 mt-3 flex gap-2 overflow-x-auto px-5 pt-1 pb-4 no-scrollbar">
        {#each CATEGORIES as cat}
          <button
            type="button"
            onclick={() => selectCategory(cat)}
            class="shrink-0 cursor-pointer rounded-full px-5 py-2 text-xs font-semibold transition {activeCategory ===
            cat
              ? 'bg-[#2E7CF6] text-white shadow-[0_8px_18px_-6px_rgba(46,124,246,0.42)]'
              : 'bg-white text-slate-600 shadow-[0_4px_14px_-4px_rgba(15,23,42,0.06)] hover:bg-slate-50'}"
          >
            {cat}
          </button>
        {/each}
      </div>

      {#if loading}
        <div class="mt-10 rounded-[26px] bg-white p-8 text-center text-sm text-slate-400">
          Memuat daftar kelas...
        </div>
      {:else if courses.length === 0}
        <div class="mt-8 rounded-[28px] bg-white p-7 text-center shadow-[0_8px_24px_rgba(15,23,42,0.04)]">
          <div class="mx-auto flex h-14 w-14 items-center justify-center rounded-full bg-[#F4F5FA] text-lg font-bold text-[#5B57F5]">
            LMS
          </div>
          <h2 class="mt-3 text-base font-bold text-slate-900">Belum ada kelas</h2>
          <p class="mt-1 text-xs text-slate-400">
            Tambahkan kelas baru atau muat contoh kelas untuk mulai belajar.
          </p>
          <div class="mt-5 flex flex-col gap-2.5">
            <button
              type="button"
              disabled={submitting}
              onclick={seedSampleCourses}
              class="w-full cursor-pointer rounded-full bg-[#5B57F5] py-3 text-xs font-semibold text-white shadow-sm hover:bg-[#4b47e0]"
            >
              Muat 3 Kelas Contoh
            </button>
            <button
              type="button"
              onclick={openCreateModal}
              class="w-full cursor-pointer rounded-full bg-[#F4F5FA] py-3 text-xs font-semibold text-slate-700 hover:bg-slate-200"
            >
              + Tambah Kelas Manual
            </button>
          </div>
        </div>
      {:else}
        <!-- Recommended Carousel -->
        <section class="mt-2">
          <div class="mb-1 flex items-center justify-between">
            <h2 class="text-base font-bold text-slate-900">Recommended</h2>
            <a
              href="/courses"
              class="text-xs font-medium text-slate-400 hover:text-slate-600"
            >
              Show All
            </a>
          </div>

          <div class="-mx-5 flex snap-x scroll-pl-5 gap-3.5 overflow-x-auto px-5 pt-2 pb-7 no-scrollbar">
            {#each courses as course, index (course.id)}
              <CourseCardFeatured
                {course}
                featured={index === 0}
                onOpen={(c) => (selectedCourse = c)}
                onQuickStart={handleQuickStart}
              />
            {/each}
          </div>
        </section>

        <!-- New Course Update -->
        <section class="mt-1">
          <div class="mb-3 flex items-center justify-between">
            <h2 class="text-base font-bold text-slate-900">New course update</h2>
            {#if canCreateCourse}
              <button
                type="button"
                onclick={openCreateModal}
                class="cursor-pointer text-xs font-medium text-[#1646CE] hover:underline"
              >
                + Tambah
              </button>
            {/if}
          </div>

          <div class="space-y-3">
            {#each courses as course (course.id)}
              <CourseListItem {course} onOpen={(c) => (selectedCourse = c)} />
            {/each}
          </div>
        </section>
      {/if}
    {/if}
  </main>
</div>

{#if user && !selectedCourse && !showFormModal && !showCalendar}
  <BottomNav />
{/if}

{#if showCalendar}
  <CalendarDrawer
    {courses}
    onClose={() => (showCalendar = false)}
    onSelectCourse={(c) => (selectedCourse = c)}
  />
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
