<script lang="ts">
    import { Link } from '@inertiajs/svelte';

    let { error }: { error: { status: number; message: string } } = $props();

    const messages: Record<number, string> = {
        403: 'Ez a kérés nem engedélyezett. Frissítsd az oldalt, és próbáld újra.',
        404: 'Ez az oldal nem található.',
        405: 'Ez az oldal így nem nyitható meg.',
        413: 'A feltöltött fájl túl nagy.',
        503: 'A művelet túl sokáig tartott. Próbáld újra.',
    };
</script>

<svelte:head>
    <title>Hiba · Hallatlan</title>
</svelte:head>

<main class="flex min-h-screen flex-col items-center justify-center gap-4 bg-white px-6 text-stone-600">
    <div class="flex items-center gap-4">
        <span class="border-r border-stone-200 pr-4 text-lg font-semibold text-stone-900">{error.status}</span>
        <p>{messages[error.status] ?? 'Váratlan hiba történt. Próbáld újra.'}</p>
    </div>
    <Link class="link" href="/cards">Vissza a kártyákhoz</Link>
</main>
