<script lang="ts">
  import type { Course } from '$lib/types';

  interface Props {
    course: Course;
    featured?: boolean;
    onOpen: (course: Course) => void;
    onQuickStart: (course: Course) => void;
  }

  let { course, featured = false, onOpen, onQuickStart }: Props = $props();
</script>

<div
  class="w-[238px] shrink-0 snap-start rounded-[28px] p-5 transition active:scale-[0.98] {featured
    ? 'bg-gradient-to-b from-[#49A5FF] via-[#2264EA] to-[#1342C7] text-white shadow-[0_14px_30px_-8px_rgba(34,100,234,0.4)]'
    : 'border border-slate-100/80 bg-white text-slate-900 shadow-[0_10px_28px_-8px_rgba(15,23,42,0.08)]'}"
>
  <div class="mb-4 flex items-center gap-2.5">
    <div
      class="flex h-9 w-9 items-center justify-center rounded-full text-xs font-bold {featured
        ? 'bg-white/20 text-white'
        : 'bg-[#EEF3FF] text-[#1646CE]'}"
    >
      {course.category.slice(0, 2).toUpperCase()}
    </div>
    <span class="truncate text-sm font-medium {featured ? 'text-white/90' : 'text-slate-600'}">
      {course.instructor}
    </span>
  </div>

  <h3 class="line-clamp-2 min-h-[3.25rem] text-lg font-bold leading-snug">
    {course.title}
  </h3>

  <p class="mt-2 text-xs font-medium {featured ? 'text-sky-100' : 'text-slate-400'}">
    {course.duration} • {course.level}
  </p>

  <div class="mt-5 flex items-center gap-2">
    <button
      type="button"
      onclick={() => onQuickStart(course)}
      class="flex-1 cursor-pointer rounded-full py-2.5 text-xs font-semibold transition {featured
        ? 'bg-white text-[#1342C7] hover:bg-slate-100'
        : 'border-[1.5px] border-[#2E7CF6] bg-transparent text-[#2E7CF6] hover:bg-[#EEF3FF]'}"
    >
      {course.progress === 'completed'
        ? 'Ulangi Kelas'
        : course.progress === 'in_progress'
          ? 'Lanjut Belajar'
          : 'Mulai Kelas'}
    </button>

    <button
      type="button"
      aria-label="Lihat detail kelas"
      onclick={() => onOpen(course)}
      class="flex h-10 w-10 shrink-0 cursor-pointer items-center justify-center rounded-full transition {featured
        ? 'bg-white text-[#1342C7] hover:bg-slate-100'
        : 'bg-[#EEF3FF] text-[#2E7CF6] hover:bg-blue-100'}"
    >
      <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
        <path stroke-linecap="round" stroke-linejoin="round" d="M7 17L17 7M17 7H8M17 7V16" />
      </svg>
    </button>
  </div>
</div>
