<script lang="ts">
  import { page } from '$app/stores';

  const navItems = [
    { href: '/home', label: 'Home', icon: 'home' },
    { href: '/articles', label: 'Artikel', icon: 'article' },
    { href: '/courses', label: 'Kelas', icon: 'grid' },
    { href: '/profile', label: 'Profil', icon: 'user' },
  ] as const;

  function isActive(href: string, pathname: string): boolean {
    return pathname === href || pathname.startsWith(`${href}/`);
  }
</script>

<nav
  aria-label="Navigasi bawah"
  class="fixed bottom-0 left-1/2 z-40 w-full max-w-md -translate-x-1/2 border-t border-slate-100 bg-white/95 px-2 pt-2 pb-2.5 shadow-[0_-4px_20px_-6px_rgba(15,23,42,0.06)] backdrop-blur-md"
>
  <ul class="grid grid-cols-4">
    {#each navItems as item}
      {@const active = isActive(item.href, $page.url.pathname)}
      <li>
        <a
          href={item.href}
          class="flex flex-col items-center justify-center gap-1 py-1 text-[11px] font-medium transition {active
            ? 'font-semibold text-[#2E7CF6]'
            : 'text-slate-400 hover:text-slate-700'}"
        >
          {#if item.icon === 'article'}
            <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                d="M19 5H5a2 2 0 00-2 2v10a2 2 0 002 2h14a2 2 0 002-2V7a2 2 0 00-2-2zM7 9h6M7 13h10M7 16h7"
              />
            </svg>
          {:else if item.icon === 'home'}
            <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                d="M3 10.5L12 3l9 7.5V20a1 1 0 01-1 1h-5.5v-6h-5v6H4a1 1 0 01-1-1v-9.5z"
              />
            </svg>
          {:else if item.icon === 'grid'}
            <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <rect x="3" y="3" width="7.5" height="7.5" rx="2" />
              <rect x="13.5" y="3" width="7.5" height="7.5" rx="2" />
              <rect x="3" y="13.5" width="7.5" height="7.5" rx="2" />
              <rect x="13.5" y="13.5" width="7.5" height="7.5" rx="2" />
            </svg>
          {:else}
            <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <circle cx="12" cy="8" r="4" />
              <path stroke-linecap="round" d="M5 20a7 7 0 0114 0" />
            </svg>
          {/if}
          <span>{item.label}</span>
        </a>
      </li>
    {/each}
  </ul>
</nav>
