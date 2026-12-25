<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import type { PageLink } from '../types';

    let { links }: { links: PageLink[] } = $props();

    const pageLabel = (label: string) => label.replace('&laquo;', '«').replace('&raquo;', '»');
</script>

{#if links.length > 3}
    <nav class="flex flex-wrap gap-2" aria-label="Lapozás">
        {#each links as link, position (position)}
            {#if link.url}
                <Link href={link.url} class={link.active ? 'px-2 font-semibold' : 'link px-2'}>
                    {pageLabel(link.label)}
                </Link>
            {:else}
                <span class="px-2 text-stone-400">{pageLabel(link.label)}</span>
            {/if}
        {/each}
    </nav>
{/if}
