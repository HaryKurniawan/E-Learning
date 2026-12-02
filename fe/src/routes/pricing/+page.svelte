<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  import { fetchMe } from '$lib/api';

  let billingCycle = $state<'monthly' | 'yearly'>('monthly');
  let selectedPlan = $state('free');
  let toast = $state('');

  const plans = [
    {
      id: 'free',
      name: 'Starter',
      badge: 'Gratis',
      monthlyPrice: 'Rp 0',
      yearlyPrice: 'Rp 0',
      desc: 'Cocok untuk mulai belajar dasar dan membaca artikel pilihan.',
      features: [
        'Akses artikel & materi dasar',
        'Simpan hingga 10 bookmark',
        'Kalender & jadwal belajar',
      ],
      featured: false,
    },
    {
      id: 'pro',
      name: 'Pro Learner',
      badge: 'Paling Populer',
      monthlyPrice: 'Rp 79.000',
      yearlyPrice: 'Rp 63.000',
      desc: 'Buka semua kelas premium, sertifikat resmi, dan sesi live mentoring.',
      features: [
        'Semua kelas & silabus lengkap',
        'Sertifikat kelulusan terverifikasi',
        'Live mentoring mingguan',
        'Unlimited bookmark & catatan',
      ],
      featured: true,
    },
    {
      id: 'team',
      name: 'Team / Campus',
      badge: 'Untuk Tim',
      monthlyPrice: 'Rp 249.000',
      yearlyPrice: 'Rp 199.000',
      desc: 'Kelola hingga 10 anggota dengan dashboard progres pemateri.',
      features: [
        'Semua fitur Pro Learner',
        'Hingga 10 akun pelajar',
        'Laporan progres & analitik tim',
      ],
      featured: false,
    },
  ];

  onMount(async () => {
    try {
      await fetchMe();
    } catch {
      await goto('/login');
    }
  });

  function choosePlan(planId: string, planName: string) {
    selectedPlan = planId;
    toast = `Paket ${planName} (${billingCycle === 'monthly' ? 'Bulanan' : 'Tahunan'}) dipilih!`;
    setTimeout(() => {
      toast = '';
    }, 2600);
  }
</script>

<div class="flex min-h-screen justify-center bg-[#E2E9F7] antialiased">
  <main class="min-h-screen w-full max-w-md bg-[#F3F6FC] px-5 pt-6 pb-16 shadow-[0_20px_60px_-15px_rgba(15,23,42,0.1)]">
    <!-- Top Header -->
    <header class="flex items-center justify-between">
      <a
        href="/profile"
        aria-label="Kembali ke profil"
        class="flex h-10 w-10 items-center justify-center rounded-full bg-white text-slate-800 shadow-[0_4px_14px_rgba(15,23,42,0.05)] transition hover:bg-slate-50"
      >
        <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
          <path stroke-linecap="round" stroke-linejoin="round" d="M15 18l-6-6 6-6" />
        </svg>
      </a>
      <h1 class="text-base font-bold text-slate-900">Paket Langganan</h1>
      <div class="w-10"></div>
    </header>

    {#if toast}
      <div
        role="status"
        class="fixed bottom-6 left-1/2 z-50 -translate-x-1/2 rounded-full bg-[#13141A] px-5 py-2.5 text-xs font-semibold text-white shadow-xl"
      >
        {toast}
      </div>
    {/if}

    <div class="mt-5 text-center">
      <h2 class="text-xl font-bold text-slate-900">Upgrade Skill Tanpa Batas</h2>
      <p class="mt-1 text-xs text-slate-400">Pilih paket belajar yang sesuai kebutuhan Anda</p>
    </div>

    <!-- Billing Cycle Toggle -->
    <div class="mt-5 grid grid-cols-2 rounded-full bg-white p-1 shadow-[0_6px_20px_-6px_rgba(15,23,42,0.06)]">
      <button
        type="button"
        onclick={() => (billingCycle = 'monthly')}
        class="cursor-pointer rounded-full py-2.5 text-xs font-semibold transition {billingCycle ===
        'monthly'
          ? 'bg-[#2E7CF6] text-white'
          : 'text-slate-500 hover:text-slate-900'}"
      >
        Bulanan
      </button>
      <button
        type="button"
        onclick={() => (billingCycle = 'yearly')}
        class="cursor-pointer rounded-full py-2.5 text-xs font-semibold transition {billingCycle ===
        'yearly'
          ? 'bg-[#2E7CF6] text-white'
          : 'text-slate-500 hover:text-slate-900'}"
      >
        Tahunan (-20%)
      </button>
    </div>

    <!-- Pricing Cards -->
    <section class="mt-5 space-y-4">
      {#each plans as plan (plan.id)}
        {@const price = billingCycle === 'monthly' ? plan.monthlyPrice : plan.yearlyPrice}
        {@const isCurrent = selectedPlan === plan.id}
        <article
          class="rounded-[28px] p-5 transition {plan.featured
            ? 'bg-gradient-to-b from-[#49A5FF] via-[#2264EA] to-[#1342C7] text-white shadow-[0_14px_30px_-8px_rgba(34,100,234,0.42)]'
            : 'border border-slate-100 bg-white text-slate-900 shadow-[0_8px_24px_-8px_rgba(15,23,42,0.06)]'}"
        >
          <div class="flex items-center justify-between">
            <h3 class="text-base font-bold">{plan.name}</h3>
            <span
              class="rounded-full px-3 py-1 text-[10px] font-semibold {plan.featured
                ? 'bg-white/20 text-white'
                : 'bg-[#EEF3FF] text-[#2E7CF6]'}"
            >
              {plan.badge}
            </span>
          </div>

          <div class="mt-3 flex items-baseline gap-1">
            <span class="text-2xl font-bold">{price}</span>
            <span class="text-xs {plan.featured ? 'text-sky-100' : 'text-slate-400'}">/ bulan</span>
          </div>

          <p class="mt-2 text-xs leading-relaxed {plan.featured ? 'text-sky-100' : 'text-slate-500'}">
            {plan.desc}
          </p>

          <ul class="mt-4 space-y-2 text-xs">
            {#each plan.features as feat}
              <li class="flex items-center gap-2">
                <span
                  class="flex h-4 w-4 shrink-0 items-center justify-center rounded-full text-[10px] font-bold {plan.featured
                    ? 'bg-white/20 text-white'
                    : 'bg-[#EEF3FF] text-[#2E7CF6]'}"
                >
                  ✓
                </span>
                <span>{feat}</span>
              </li>
            {/each}
          </ul>

          <button
            type="button"
            onclick={() => choosePlan(plan.id, plan.name)}
            class="mt-5 w-full cursor-pointer rounded-full py-3 text-xs font-semibold transition {plan.featured
              ? 'bg-white text-[#1342C7] hover:bg-slate-100'
              : isCurrent
                ? 'bg-[#2E7CF6] text-white'
                : 'border-[1.5px] border-[#2E7CF6] bg-transparent text-[#2E7CF6] hover:bg-[#EEF3FF]'}"
          >
            {isCurrent ? 'Paket Aktif' : `Pilih ${plan.name}`}
          </button>
        </article>
      {/each}
    </section>
  </main>
</div>
