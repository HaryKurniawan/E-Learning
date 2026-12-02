<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  import { fetchMe } from '$lib/api';

  onMount(async () => {
    try {
      await fetchMe();
      await goto('/home');
    } catch {
      await goto('/login');
    }
  });
</script>

<div class="flex min-h-screen items-center justify-center bg-slate-950 text-sm text-slate-400">
  Mengalihkan...
</div>
