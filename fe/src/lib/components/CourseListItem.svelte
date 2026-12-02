<script lang="ts">
  import { PROGRESS_LABELS, formatRelativeTime } from '$lib/constants';
  import type { Course } from '$lib/types';

  interface Props {
    course: Course;
    onOpen: (course: Course) => void;
  }

  let { course, onOpen }: Props = $props();
</script>

<article
  class="rounded-[26px] border border-slate-100/80 bg-white p-4 shadow-[0_8px_26px_-8px_rgba(15,23,42,0.07)] transition hover:shadow-[0_12px_30px_-8px_rgba(15,23,42,0.1)]"
>
  <div class="flex items-start justify-between gap-3">
    <div class="flex min-w-0 items-center gap-3.5">
      <div
        class="flex h-12 w-12 shrink-0 items-center justify-center rounded-full bg-[#EEF3FF] text-sm font-bold text-[#2E7CF6]"
      >
        {course.category.slice(0, 2).toUpperCase()}
      </div>

      <div class="min-w-0">
        <h3 class="truncate text-base font-bold text-slate-900">{course.title}</h3>
        <p class="mt-0.5 truncate text-xs text-slate-400">
          {course.instructor} • {course.duration}
        </p>
      </div>
    </div>

    <span class="shrink-0 text-[11px] font-medium text-slate-400">
      {formatRelativeTime(course.updated_at)}
    </span>
  </div>

  <div class="mt-4 flex items-center justify-between gap-2">
    <div class="flex flex-wrap gap-2">
      <span class="rounded-full bg-[#F3F6FC] px-3.5 py-1.5 text-xs font-medium text-slate-600">
        {course.level}
      </span>
      <span
        class="rounded-full px-3.5 py-1.5 text-xs font-medium {course.progress === 'completed'
          ? 'bg-emerald-50 text-emerald-600'
          : course.progress === 'in_progress'
            ? 'bg-[#EEF3FF] text-[#2E7CF6]'
            : 'bg-[#F3F6FC] text-slate-600'}"
      >
        {PROGRESS_LABELS[course.progress]}
      </span>
    </div>

    <button
      type="button"
      aria-label="Buka detail kelas"
      onclick={() => onOpen(course)}
      class="flex h-10 w-10 shrink-0 cursor-pointer items-center justify-center rounded-full border-[1.5px] border-[#2E7CF6] bg-white text-[#2E7CF6] transition hover:bg-[#EEF3FF]"
    >
      <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
        <path stroke-linecap="round" stroke-linejoin="round" d="M7 17L17 7M17 7H8M17 7V16" />
      </svg>
    </button>
  </div>
</article>
