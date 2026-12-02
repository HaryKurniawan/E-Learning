<script lang="ts">
  import { PROGRESS_LABELS } from '$lib/constants';
  import type { Course, CourseProgress } from '$lib/types';

  interface Props {
    course: Course;
    canManage?: boolean;
    onClose: () => void;
    onEdit: (course: Course) => void;
    onDelete: (course: Course) => void | Promise<void>;
    onUpdateProgress: (course: Course, progress: CourseProgress) => void | Promise<void>;
  }

  let { course, canManage = false, onClose, onEdit, onDelete, onUpdateProgress }: Props = $props();

  let activeTab = $state<'description' | 'syllabus'>('description');

  const syllabusItems = $derived(
    course.syllabus
      .split('\n')
      .map((s) => s.trim())
      .filter(Boolean),
  );

  function nextProgress(): CourseProgress {
    if (course.progress === 'not_started') return 'in_progress';
    if (course.progress === 'in_progress') return 'completed';
    return 'in_progress';
  }

  function nextCtaLabel(): string {
    if (course.progress === 'not_started') return 'Mulai Belajar';
    if (course.progress === 'in_progress') return 'Tandai Selesai';
    return 'Belajar Lagi';
  }
</script>

<div class="fixed inset-0 z-50 flex justify-center bg-slate-900/35 backdrop-blur-xs">
  <div class="flex h-full w-full max-w-md flex-col bg-[#F5F6FB]">
    <div class="flex items-center justify-between px-5 pt-6 pb-4">
      <button
        type="button"
        aria-label="Kembali"
        onclick={onClose}
        class="flex h-10 w-10 cursor-pointer items-center justify-center rounded-full bg-white text-slate-800 shadow-sm transition hover:bg-slate-100"
      >
        <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
          <path stroke-linecap="round" stroke-linejoin="round" d="M15 18l-6-6 6-6" />
        </svg>
      </button>

      <span class="text-sm font-semibold text-slate-800">{course.instructor}</span>

      {#if canManage}
        <button
          type="button"
          aria-label="Edit kelas"
          onclick={() => onEdit(course)}
          class="flex h-10 w-10 cursor-pointer items-center justify-center rounded-full bg-white text-slate-700 shadow-sm transition hover:bg-slate-100"
        >
          <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              d="M11 4H4a2 2 0 00-2 2v14a2 2 0 002 2h14a2 2 0 002-2v-7"
            />
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              d="M18.5 2.5a2.121 2.121 0 013 3L12 15l-4 1 1-4 9.5-9.5z"
            />
          </svg>
        </button>
      {:else}
        <div class="w-10"></div>
      {/if}
    </div>

    <div class="flex-1 overflow-y-auto rounded-t-[32px] bg-white px-6 pt-7 pb-28 shadow-[0_-8px_30px_rgba(15,23,42,0.05)]">
      <div class="flex flex-col items-center text-center">
        <div
          class="flex h-16 w-16 items-center justify-center rounded-full bg-[#EEF3FF] text-lg font-bold text-[#1646CE]"
        >
          {course.category.slice(0, 2).toUpperCase()}
        </div>

        <h2 class="mt-4 text-xl font-bold text-slate-900">{course.title}</h2>
        <p class="mt-1 text-sm font-medium text-slate-400">{course.duration}</p>

        <div class="mt-4 flex flex-wrap justify-center gap-2">
          <span class="rounded-full bg-[#F3F6FC] px-3.5 py-1.5 text-xs font-medium text-slate-600">
            {course.category}
          </span>
          <span class="rounded-full bg-[#F3F6FC] px-3.5 py-1.5 text-xs font-medium text-slate-600">
            {course.level}
          </span>
          <span class="rounded-full bg-[#EEF3FF] px-3.5 py-1.5 text-xs font-medium text-[#1646CE]">
            {PROGRESS_LABELS[course.progress]}
          </span>
        </div>
      </div>

      <div class="mt-6 grid grid-cols-2 rounded-full bg-[#F3F6FC] p-1">
        <button
          type="button"
          onclick={() => (activeTab = 'description')}
          class="cursor-pointer rounded-full py-2.5 text-xs font-semibold transition {activeTab ===
          'description'
            ? 'bg-[#2E7CF6] text-white shadow-sm'
            : 'text-slate-600 hover:text-slate-900'}"
        >
          Description
        </button>
        <button
          type="button"
          onclick={() => (activeTab = 'syllabus')}
          class="cursor-pointer rounded-full py-2.5 text-xs font-semibold transition {activeTab ===
          'syllabus'
            ? 'bg-[#2E7CF6] text-white shadow-sm'
            : 'text-slate-600 hover:text-slate-900'}"
        >
          Silabus ({syllabusItems.length})
        </button>
      </div>

      {#if activeTab === 'description'}
        <div class="mt-6 space-y-4">
          <div>
            <h3 class="text-sm font-bold text-slate-900">Tentang Kelas</h3>
            <p class="mt-2 text-sm leading-relaxed text-slate-500">
              {course.description || 'Belum ada deskripsi untuk kelas ini.'}
            </p>
          </div>
        </div>
      {:else}
        <div class="mt-6">
          <h3 class="text-sm font-bold text-slate-900">Materi Pembelajaran</h3>
          {#if syllabusItems.length === 0}
            <p class="mt-2 text-sm text-slate-400">Belum ada daftar silabus.</p>
          {:else}
            <ul class="mt-3 space-y-2.5">
              {#each syllabusItems as item, idx}
                <li class="flex items-start gap-3 rounded-2xl bg-[#F5F6FB] px-3.5 py-2.5 text-sm text-slate-700">
                  <span
                    class="flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-white text-xs font-bold text-[#1646CE] shadow-2xs"
                  >
                    {idx + 1}
                  </span>
                  <span class="pt-0.5">{item}</span>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      {/if}
    </div>

    <div class="fixed bottom-0 flex w-full max-w-md items-center gap-3 bg-white/95 px-6 py-4 backdrop-blur-sm">
      {#if canManage}
        <button
          type="button"
          aria-label="Hapus kelas"
          onclick={() => onDelete(course)}
          class="flex h-12 w-12 shrink-0 cursor-pointer items-center justify-center rounded-full border border-rose-200 bg-rose-50 text-rose-500 transition hover:bg-rose-500 hover:text-white"
        >
          <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              d="M3 6h18M8 6V4a1 1 0 011-1h6a1 1 0 011 1v2m2 0v14a2 2 0 01-2 2H8a2 2 0 01-2-2V6h12z"
            />
          </svg>
        </button>
      {/if}

      <button
        type="button"
        onclick={() => onUpdateProgress(course, nextProgress())}
        class="flex-1 cursor-pointer rounded-full bg-[#2E7CF6] py-3.5 text-sm font-semibold text-white shadow-[0_10px_24px_-6px_rgba(46,124,246,0.42)] transition hover:bg-[#1E68E6]"
      >
        {nextCtaLabel()}
      </button>
    </div>
  </div>
</div>
