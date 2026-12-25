<script lang="ts">
    import { Link, page, router } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';

    interface Props {
        title: string;
        children: Snippet;
    }

    let { title, children }: Props = $props();

    const sections = [
        { href: '/cards', label: 'Kártyák' },
        { href: '/imports/create', label: 'Importálás' },
        { href: '/prompts', label: 'AI-prompt' },
        { href: '/decks', label: 'Paklik' },
        { href: '/designs', label: 'Dizájnok' },
        { href: '/prints/create', label: 'Nyomtatás' },
        { href: '/printers', label: 'Nyomtatók' },
        { href: '/prints', label: 'Előzmények' },
    ];

    // The first match wins, so a longer path has to come before its own beginning.
    let current = $derived(sections.find((section) => page.url.startsWith(section.href)));

    let isUnreachable = $state(false);

    $effect(() => {
        const stopErrors = router.on('networkError', () => {
            isUnreachable = true;

            return false;
        });
        const stopSuccesses = router.on('success', () => {
            isUnreachable = false;
        });

        return () => {
            stopErrors();
            stopSuccesses();
        };
    });

    let message = $derived(typeof page.flash.message === 'string' ? page.flash.message : null);
</script>

<svelte:head>
    <title>{title} · Hallatlan</title>
</svelte:head>

<div class="min-h-screen bg-stone-50 text-stone-900">
    <header class="border-b border-stone-200 bg-white">
        <nav class="mx-auto flex max-w-5xl flex-wrap items-center gap-x-6 gap-y-2 px-6 py-3">
            <span class="font-semibold">Hallatlan</span>
            {#each sections as section (section.href)}
                <Link
                    href={section.href}
                    class={section === current
                        ? 'font-semibold text-amber-800'
                        : 'text-stone-600 hover:text-stone-900'}
                >
                    {section.label}
                </Link>
            {/each}
        </nav>
    </header>

    <main class="mx-auto flex max-w-5xl flex-col gap-6 px-6 py-8">
        {#if isUnreachable}
            <p class="rounded border border-red-300 bg-red-50 px-4 py-2" role="alert">
                Az alkalmazás nem válaszol. Nézd meg, fut-e még, aztán próbáld újra.
            </p>
        {/if}
        {#if message}
            <p class="rounded border border-amber-300 bg-amber-50 px-4 py-2" role="status">{message}</p>
        {/if}
        <h1 class="text-2xl font-semibold">{title}</h1>
        {@render children()}
    </main>

    <footer class="mx-auto flex max-w-5xl flex-wrap items-center gap-x-4 gap-y-1 px-6 pb-8 text-sm text-stone-600">
        <a class="link" href="/backup" download>Biztonsági mentés letöltése</a>
        <span>Minden kártya, beállítás és feltöltött kép egy ZIP-ben. A válaszok is benne vannak.</span>
    </footer>
</div>
