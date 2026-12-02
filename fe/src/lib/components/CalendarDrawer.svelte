<script lang="ts">
  import { fade, fly } from 'svelte/transition';
  import type { Course } from '$lib/types';

  interface DeadlineItem {
    id: number;
    dateKey: string; // YYYY-MM-DD
    title: string;
    courseTitle: string;
    courseId: number;
    time: string;
    type: 'Deadline' | 'Live Class' | 'Quiz';
  }

  interface Props {
    courses: Course[];
    onClose: () => void;
    onSelectCourse: (course: Course) => void;
  }

  let { courses, onClose, onSelectCourse }: Props = $props();

  const today = new Date();
  let viewYear = $state(today.getFullYear());
  let viewMonth = $state(today.getMonth());
  let selectedDateKey = $state(formatKey(today));
  let showAll = $state(false);

  const monthNames = [
    'Januari',
    'Februari',
    'Maret',
    'April',
    'Mei',
    'Juni',
    'Juli',
    'Agustus',
    'September',
    'Oktober',
    'November',
    'Desember',
  ];

  const dayNames = ['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min'];

  function formatKey(d: Date): string {
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    return `${y}-${m}-${day}`;
  }

  // Generate realistic LMS deadlines connected to the user's courses
  const deadlines = $derived.by<DeadlineItem[]>(() => {
    const offsets = [0, 2, 4, 7, 10];
    const labels: Array<{ prefix: string; time: string; type: DeadlineItem['type'] }> = [
      { prefix: 'Submit Tugas', time: '23:59 WIB', type: 'Deadline' },
      { prefix: 'Live Mentoring', time: '19:30 WIB', type: 'Live Class' },
      { prefix: 'Quiz Modul', time: '21:00 WIB', type: 'Quiz' },
      { prefix: 'Review Proyek', time: '23:59 WIB', type: 'Deadline' },
    ];

    return courses.map((course, idx) => {
      const d = new Date(today);
      d.setDate(today.getDate() + offsets[idx % offsets.length]);
      const meta = labels[idx % labels.length];
      return {
        id: course.id,
        dateKey: formatKey(d),
        title: `${meta.prefix}: ${course.title}`,
        courseTitle: course.instructor,
        courseId: course.id,
        time: meta.time,
        type: meta.type,
      };
    });
  });

  const deadlineDateSet = $derived(new Set(deadlines.map((d) => d.dateKey)));

  const calendarDays = $derived.by(() => {
    const firstDay = new Date(viewYear, viewMonth, 1);
    const daysInMonth = new Date(viewYear, viewMonth + 1, 0).getDate();
    // Monday = 0 ... Sunday = 6
    const startOffset = (firstDay.getDay() + 6) % 7;

    const cells: Array<{ day: number | null; key: string }> = [];
    for (let i = 0; i < startOffset; i++) {
      cells.push({ day: null, key: `empty-${i}` });
    }
    for (let day = 1; day <= daysInMonth; day++) {
      const d = new Date(viewYear, viewMonth, day);
      cells.push({ day, key: formatKey(d) });
    }
    return cells;
  });

  const visibleDeadlines = $derived(
    showAll ? deadlines : deadlines.filter((d) => d.dateKey === selectedDateKey),
  );

  function prevMonth() {
    if (viewMonth === 0) {
      viewMonth = 11;
      viewYear -= 1;
    } else {
      viewMonth -= 1;
    }
  }

  function nextMonth() {
    if (viewMonth === 11) {
      viewMonth = 0;
      viewYear += 1;
    } else {
      viewMonth += 1;
    }
  }

  function openCourseById(courseId: number) {
    const found = courses.find((c) => c.id === courseId);
    if (found) {
      onClose();
      onSelectCourse(found);
    }
  }
</script>

<div
  transition:fade={{ duration: 200 }}
  class="fixed inset-0 z-50 flex justify-center bg-slate-900/35 backdrop-blur-xs"
>
  <div class="relative flex h-full w-full max-w-md justify-end overflow-hidden">
    <aside
      transition:fly={{ x: 420, duration: 280, opacity: 1 }}
      class="flex h-full w-full flex-col bg-[#F3F6FC] shadow-2xl"
    >
      <!-- Top Header -->
      <header class="flex items-center justify-between px-5 pt-6 pb-4">
        <button
          type="button"
          aria-label="Tutup kalender"
          onclick={onClose}
          class="flex h-10 w-10 cursor-pointer items-center justify-center rounded-full bg-white text-slate-800 shadow-[0_4px_14px_rgba(15,23,42,0.05)] transition hover:bg-slate-50"
        >
          <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M15 18l-6-6 6-6" />
          </svg>
        </button>

        <h2 class="text-base font-bold text-slate-900">Kalender &amp; Deadline</h2>

        <button
          type="button"
          onclick={() => (showAll = !showAll)}
          class="cursor-pointer rounded-full px-3 py-1.5 text-xs font-semibold transition {showAll
            ? 'bg-[#2E7CF6] text-white'
            : 'bg-white text-[#2E7CF6] shadow-2xs'}"
        >
          {showAll ? 'Tanggal' : 'Semua'}
        </button>
      </header>

      <div class="flex-1 overflow-y-auto px-5 pb-10">
        <!-- Calendar Card -->
        <section class="rounded-[28px] bg-white p-4 shadow-[0_10px_28px_-8px_rgba(15,23,42,0.06)]">
          <div class="mb-4 flex items-center justify-between">
            <button
              type="button"
              aria-label="Bulan sebelumnya"
              onclick={prevMonth}
              class="flex h-8 w-8 cursor-pointer items-center justify-center rounded-full bg-[#F3F6FC] text-slate-600 hover:bg-[#EEF3FF] hover:text-[#2E7CF6]"
            >
              &lsaquo;
            </button>
            <span class="text-sm font-bold text-slate-900">
              {monthNames[viewMonth]} {viewYear}
            </span>
            <button
              type="button"
              aria-label="Bulan berikutnya"
              onclick={nextMonth}
              class="flex h-8 w-8 cursor-pointer items-center justify-center rounded-full bg-[#F3F6FC] text-slate-600 hover:bg-[#EEF3FF] hover:text-[#2E7CF6]"
            >
              &rsaquo;
            </button>
          </div>

          <div class="grid grid-cols-7 gap-1 text-center text-[11px] font-semibold text-slate-400">
            {#each dayNames as name}
              <div class="py-1">{name}</div>
            {/each}
          </div>

          <div class="mt-1 grid grid-cols-7 gap-1 text-center">
            {#each calendarDays as cell}
              {#if cell.day === null}
                <div class="h-10"></div>
              {:else}
                {@const isSelected = !showAll && selectedDateKey === cell.key}
                {@const hasEvent = deadlineDateSet.has(cell.key)}
                <button
                  type="button"
                  onclick={() => {
                    showAll = false;
                    selectedDateKey = cell.key;
                  }}
                  class="relative flex h-10 cursor-pointer flex-col items-center justify-center rounded-full text-xs font-semibold transition {isSelected
                    ? 'bg-[#2E7CF6] text-white shadow-[0_6px_14px_-4px_rgba(46,124,246,0.45)]'
                    : 'text-slate-700 hover:bg-[#F3F6FC]'}"
                >
                  <span>{cell.day}</span>
                  {#if hasEvent}
                    <span
                      class="mt-0.5 h-1 w-1 rounded-full {isSelected ? 'bg-white' : 'bg-[#2E7CF6]'}"
                    ></span>
                  {/if}
                </button>
              {/if}
            {/each}
          </div>
        </section>

        <!-- Deadlines List -->
        <section class="mt-5">
          <div class="mb-3 flex items-center justify-between">
            <h3 class="text-sm font-bold text-slate-900">
              {showAll ? 'Semua Deadline' : `Jadwal (${selectedDateKey})`}
            </h3>
            <span class="text-xs text-slate-400">{visibleDeadlines.length} agenda</span>
          </div>

          {#if visibleDeadlines.length === 0}
            <div class="rounded-[24px] bg-white p-6 text-center shadow-[0_8px_24px_-6px_rgba(15,23,42,0.05)]">
              <p class="text-xs font-semibold text-slate-600">Tidak ada deadline di tanggal ini</p>
              <button
                type="button"
                onclick={() => (showAll = true)}
                class="mt-3 cursor-pointer rounded-full bg-[#EEF3FF] px-4 py-2 text-xs font-semibold text-[#2E7CF6]"
              >
                Lihat Semua Deadline
              </button>
            </div>
          {:else}
            <div class="space-y-3">
              {#each visibleDeadlines as item (item.id)}
                <div
                  role="button"
                  tabindex="0"
                  onclick={() => openCourseById(item.courseId)}
                  onkeydown={(e) => e.key === 'Enter' && openCourseById(item.courseId)}
                  class="flex cursor-pointer items-center justify-between gap-3 rounded-[24px] bg-white p-4 shadow-[0_8px_24px_-6px_rgba(15,23,42,0.06)] transition hover:bg-[#EEF3FF]/40"
                >
                  <div class="min-w-0 flex-1">
                    <div class="flex items-center gap-2">
                      <span
                        class="rounded-full px-2.5 py-0.5 text-[10px] font-semibold {item.type ===
                        'Deadline'
                          ? 'bg-rose-50 text-rose-600'
                          : item.type === 'Quiz'
                            ? 'bg-amber-50 text-amber-600'
                            : 'bg-[#EEF3FF] text-[#2E7CF6]'}"
                      >
                        {item.type}
                      </span>
                      <span class="text-[11px] text-slate-400">{item.dateKey} • {item.time}</span>
                    </div>
                    <h4 class="mt-1.5 truncate text-sm font-bold text-slate-900">{item.title}</h4>
                    <p class="mt-0.5 truncate text-xs text-slate-400">{item.courseTitle}</p>
                  </div>

                  <span
                    class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full border-[1.5px] border-[#2E7CF6] text-[#2E7CF6]"
                  >
                    <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
                      <path stroke-linecap="round" stroke-linejoin="round" d="M7 17L17 7M17 7H8M17 7V16" />
                    </svg>
                  </span>
                </div>
              {/each}
            </div>
          {/if}
        </section>
      </div>
    </aside>
  </div>
</div>
