<script lang="ts">
    import { Link, page } from '@inertiajs/svelte';

    const tabs = [
        { href: '/prompts/new-questions', label: 'Új kérdések' },
        { href: '/prompts/fact-check', label: 'Ellenőrzés' },
    ];
</script>

<nav class="flex gap-6 border-b border-stone-200" aria-label="Promptok">
    {#each tabs as tab (tab.href)}
        <Link
            href={tab.href}
            class={page.url.startsWith(tab.href)
                ? 'border-b-2 border-amber-700 pb-2 font-semibold'
                : 'pb-2 text-stone-600 hover:text-stone-900'}
        >
            {tab.label}
        </Link>
    {/each}
</nav>
