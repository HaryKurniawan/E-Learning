<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  import { fetchMe, login } from '$lib/api';

  let email = $state('');
  let password = $state('');
  let loading = $state(false);
  let checking = $state(true);
  let error = $state('');

  onMount(async () => {
    try {
      await fetchMe();
      await goto('/home');
    } catch {
      checking = false;
    }
  });

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    error = '';
    loading = true;

    try {
      await login({
        email: email.trim(),
        password,
      });
      await goto('/home');
    } catch (err) {
      error = err instanceof Error ? err.message : 'Login gagal';
    } finally {
      loading = false;
    }
  }
</script>

<div class="flex min-h-screen items-center justify-center bg-[#E2E9F7] px-4 text-slate-900 antialiased">
  {#if checking}
    <p class="text-sm font-medium text-slate-500">Memeriksa sesi...</p>
  {:else}
    <div class="w-full max-w-md rounded-[32px] bg-white p-7 shadow-[0_20px_60px_rgba(15,23,42,0.08)]">
      <div class="mb-6 text-center">
        <div
          class="mx-auto mb-3 flex h-14 w-14 items-center justify-center rounded-full bg-gradient-to-b from-[#49A5FF] via-[#2264EA] to-[#1342C7] text-base font-bold text-white shadow-[0_10px_24px_rgba(34,100,234,0.35)]"
        >
          LMS
        </div>
        <h1 class="text-2xl font-bold tracking-tight text-slate-900">Selamat Datang</h1>
        <p class="mt-1 text-sm text-slate-400">Masuk untuk melanjutkan kelas Anda</p>
      </div>

      {#if error}
        <div
          role="alert"
          class="mb-4 rounded-2xl bg-rose-50 px-4 py-3 text-xs font-medium text-rose-600"
        >
          {error}
        </div>
      {/if}

      <form onsubmit={handleSubmit} class="space-y-4">
        <div>
          <label for="email" class="mb-1.5 block text-xs font-semibold text-slate-500">Email</label>
          <input
            id="email"
            type="email"
            bind:value={email}
            placeholder="nama@email.com"
            required
            class="w-full rounded-2xl bg-[#F5F6FB] px-4 py-3 text-sm text-slate-900 placeholder-slate-400 outline-none transition focus:ring-2 focus:ring-[#5B57F5]/30"
          />
        </div>

        <div>
          <label for="password" class="mb-1.5 block text-xs font-semibold text-slate-500">
            Password
          </label>
          <input
            id="password"
            type="password"
            bind:value={password}
            placeholder="Masukkan password"
            minlength={6}
            required
            class="w-full rounded-2xl bg-[#F5F6FB] px-4 py-3 text-sm text-slate-900 placeholder-slate-400 outline-none transition focus:ring-2 focus:ring-[#5B57F5]/30"
          />
        </div>

        <button
          type="submit"
          disabled={loading}
          class="w-full cursor-pointer rounded-full bg-[#2E7CF6] py-3.5 text-sm font-semibold text-white shadow-[0_10px_24px_rgba(46,124,246,0.35)] transition hover:bg-[#1E68E6] disabled:cursor-not-allowed disabled:opacity-60"
        >
          {loading ? 'Memproses...' : 'Masuk'}
        </button>
      </form>

      <p class="mt-6 text-center text-sm text-slate-400">
        Belum punya akun?
        <a href="/register" class="font-semibold text-[#1646CE] hover:underline">
          Daftar di sini
        </a>
      </p>

      <div class="mt-6 border-t border-slate-100 pt-4">
        <p class="mb-2.5 text-center text-[11px] font-semibold uppercase tracking-wider text-slate-400">
          Akun Demo (Seed)
        </p>
        <div class="grid grid-cols-3 gap-2">
          <button
            type="button"
            onclick={() => {
              email = 'admin@lms.dev';
              password = 'password123';
            }}
            class="cursor-pointer rounded-full bg-[#F5F6FB] py-2 text-xs font-semibold text-slate-700 transition hover:bg-indigo-50 hover:text-[#5B57F5]"
          >
            Admin
          </button>
          <button
            type="button"
            onclick={() => {
              email = 'mentor@lms.dev';
              password = 'password123';
            }}
            class="cursor-pointer rounded-full bg-[#F5F6FB] py-2 text-xs font-semibold text-slate-700 transition hover:bg-indigo-50 hover:text-[#5B57F5]"
          >
            Pemateri
          </button>
          <button
            type="button"
            onclick={() => {
              email = 'user@lms.dev';
              password = 'password123';
            }}
            class="cursor-pointer rounded-full bg-[#F5F6FB] py-2 text-xs font-semibold text-slate-700 transition hover:bg-indigo-50 hover:text-[#5B57F5]"
          >
            User
          </button>
        </div>
      </div>
    </div>
  {/if}
</div>
