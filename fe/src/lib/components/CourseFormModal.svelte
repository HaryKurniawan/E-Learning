<script lang="ts">
  import type {
    Course,
    CourseCategory,
    CourseLevel,
    CoursePayload,
    CourseProgress,
  } from '$lib/types';

  interface Props {
    editingCourse?: Course | null;
    submitting?: boolean;
    onSave: (payload: CoursePayload) => void | Promise<void>;
    onClose: () => void;
  }

  let { editingCourse = null, submitting = false, onSave, onClose }: Props = $props();

  let title = $state('');
  let instructor = $state('');
  let category = $state<CourseCategory>('Design');
  let level = $state<CourseLevel>('Beginner');
  let duration = $state('4h 30m');
  let progress = $state<CourseProgress>('not_started');
  let description = $state('');
  let syllabus = $state('');

  $effect(() => {
    if (editingCourse) {
      title = editingCourse.title;
      instructor = editingCourse.instructor;
      category = editingCourse.category;
      level = editingCourse.level;
      duration = editingCourse.duration;
      progress = editingCourse.progress;
      description = editingCourse.description;
      syllabus = editingCourse.syllabus;
    } else {
      title = '';
      instructor = '';
      category = 'Design';
      level = 'Beginner';
      duration = '4h 30m';
      progress = 'not_started';
      description = '';
      syllabus = '';
    }
  });

  function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    onSave({
      title: title.trim(),
      instructor: instructor.trim(),
      category,
      level,
      duration: duration.trim(),
      progress,
      description: description.trim(),
      syllabus: syllabus.trim(),
    });
  }
</script>

<div class="fixed inset-0 z-50 flex items-end justify-center bg-slate-900/40 backdrop-blur-xs sm:items-center">
  <div class="max-h-[92vh] w-full max-w-md overflow-y-auto rounded-t-[32px] bg-white p-6 shadow-2xl sm:rounded-[32px]">
    <div class="mb-5 flex items-center justify-between">
      <h2 class="text-lg font-bold text-slate-900">
        {editingCourse ? 'Edit Kelas' : 'Tambah Kelas Baru'}
      </h2>
      <button
        type="button"
        aria-label="Tutup"
        onclick={onClose}
        class="flex h-9 w-9 cursor-pointer items-center justify-center rounded-full bg-[#F4F5FA] text-slate-600 hover:bg-slate-200"
      >
        &times;
      </button>
    </div>

    <form onsubmit={handleSubmit} class="space-y-3.5">
      <div>
        <label for="c-title" class="mb-1 block text-xs font-semibold text-slate-500">Judul Kelas</label>
        <input
          id="c-title"
          type="text"
          bind:value={title}
          placeholder="Contoh: UI/UX Product Design"
          required
          class="w-full rounded-2xl bg-[#F5F6FB] px-4 py-3 text-sm text-slate-900 outline-none focus:ring-2 focus:ring-[#5B57F5]/30"
        />
      </div>

      <div class="grid grid-cols-2 gap-3">
        <div>
          <label for="c-instructor" class="mb-1 block text-xs font-semibold text-slate-500">
            Mentor / Platform
          </label>
          <input
            id="c-instructor"
            type="text"
            bind:value={instructor}
            placeholder="Contoh: Dribbble Academy"
            required
            class="w-full rounded-2xl bg-[#F5F6FB] px-4 py-3 text-sm text-slate-900 outline-none focus:ring-2 focus:ring-[#5B57F5]/30"
          />
        </div>

        <div>
          <label for="c-duration" class="mb-1 block text-xs font-semibold text-slate-500">Durasi</label>
          <input
            id="c-duration"
            type="text"
            bind:value={duration}
            placeholder="4h 30m"
            class="w-full rounded-2xl bg-[#F5F6FB] px-4 py-3 text-sm text-slate-900 outline-none focus:ring-2 focus:ring-[#5B57F5]/30"
          />
        </div>
      </div>

      <div class="grid grid-cols-3 gap-2.5">
        <div>
          <label for="c-category" class="mb-1 block text-xs font-semibold text-slate-500">Kategori</label>
          <select
            id="c-category"
            bind:value={category}
            class="w-full rounded-2xl bg-[#F5F6FB] px-3 py-3 text-xs font-medium text-slate-800 outline-none"
          >
            <option value="Design">Design</option>
            <option value="Development">Development</option>
            <option value="Marketing">Marketing</option>
            <option value="Data">Data</option>
          </select>
        </div>

        <div>
          <label for="c-level" class="mb-1 block text-xs font-semibold text-slate-500">Level</label>
          <select
            id="c-level"
            bind:value={level}
            class="w-full rounded-2xl bg-[#F5F6FB] px-3 py-3 text-xs font-medium text-slate-800 outline-none"
          >
            <option value="Beginner">Beginner</option>
            <option value="Intermediate">Intermediate</option>
            <option value="Advanced">Advanced</option>
          </select>
        </div>

        <div>
          <label for="c-progress" class="mb-1 block text-xs font-semibold text-slate-500">Status</label>
          <select
            id="c-progress"
            bind:value={progress}
            class="w-full rounded-2xl bg-[#F5F6FB] px-3 py-3 text-xs font-medium text-slate-800 outline-none"
          >
            <option value="not_started">Belum Mulai</option>
            <option value="in_progress">Sedang Belajar</option>
            <option value="completed">Selesai</option>
          </select>
        </div>
      </div>

      <div>
        <label for="c-desc" class="mb-1 block text-xs font-semibold text-slate-500">Deskripsi</label>
        <textarea
          id="c-desc"
          rows={2}
          bind:value={description}
          placeholder="Ringkasan materi yang dipelajari..."
          class="w-full rounded-2xl bg-[#F5F6FB] px-4 py-3 text-sm text-slate-900 outline-none focus:ring-2 focus:ring-[#5B57F5]/30"
        ></textarea>
      </div>

      <div>
        <label for="c-syllabus" class="mb-1 block text-xs font-semibold text-slate-500">
          Silabus (1 modul per baris)
        </label>
        <textarea
          id="c-syllabus"
          rows={3}
          bind:value={syllabus}
          placeholder="Pengenalan Design System&#10;Wireframing & Prototyping&#10;Usability Testing"
          class="w-full rounded-2xl bg-[#F5F6FB] px-4 py-3 text-sm text-slate-900 outline-none focus:ring-2 focus:ring-[#5B57F5]/30"
        ></textarea>
      </div>

      <button
        type="submit"
        disabled={submitting}
        class="mt-2 w-full cursor-pointer rounded-full bg-[#2E7CF6] py-3.5 text-sm font-semibold text-white shadow-[0_10px_24px_-6px_rgba(46,124,246,0.42)] transition hover:bg-[#1E68E6] disabled:opacity-60"
      >
        {submitting ? 'Menyimpan...' : editingCourse ? 'Simpan Perubahan' : 'Simpan Kelas'}
      </button>
    </form>
  </div>
</div>
