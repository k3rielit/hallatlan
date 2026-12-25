<script lang="ts">
    import { Link, useForm } from '@inertiajs/svelte';
    import { untrack } from 'svelte';
    import { revealAnswer } from '../../answers';
    import DuplicateWarning from '../../components/DuplicateWarning.svelte';
    import TagInput from '../../components/TagInput.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import { statuses, statusLabels, type Card, type Tag } from '../../types';

    let { card, tags }: { card: Card; tags: Tag[] } = $props();

    let revealed = $state(false);
    let revealFailed = $state(false);

    const form = useForm(
        untrack(() => ({
            question: card.question,
            answer: '',
            tags: card.tags.map((tag) => tag.name),
            source_url: '',
            note: '',
            status: card.status,
            accept_duplicates: false,
            duplicates: '',
        })),
    );

    async function reveal() {
        revealFailed = false;

        try {
            const secret = await revealAnswer(card.public_id);
            form.answer = secret.answer;
            form.note = secret.note ?? '';
            form.source_url = secret.source_url ?? '';
            revealed = true;
        } catch {
            revealFailed = true;
        }
    }

    function submit(event: SubmitEvent) {
        event.preventDefault();

        // Fields that were never revealed are left out, so the server keeps their values...
        form.transform(({ answer, note, source_url, ...visible }) =>
            revealed ? { ...visible, answer, note, source_url } : visible,
        ).put(`/cards/${card.public_id}`);
    }
</script>

<AppLayout title="Kártya szerkesztése">
    <form class="flex max-w-2xl flex-col gap-4" onsubmit={submit}>
        <label class="flex flex-col gap-1">
            <span class="font-semibold">Kérdés</span>
            <textarea class="field" rows="3" bind:value={form.question}></textarea>
            {#if form.errors.question}<span class="error">{form.errors.question}</span>{/if}
        </label>
        {#if revealed}
            <label class="flex flex-col gap-1">
                <span class="font-semibold">Válasz</span>
                <input class="field" autocomplete="off" bind:value={form.answer} />
                {#if form.errors.answer}<span class="error">{form.errors.answer}</span>{/if}
            </label>
            <label class="flex flex-col gap-1">
                <span class="font-semibold">Forrás</span>
                <input class="field" autocomplete="off" placeholder="https://" bind:value={form.source_url} />
                {#if form.errors.source_url}<span class="error">{form.errors.source_url}</span>{/if}
            </label>
            <label class="flex flex-col gap-1">
                <span class="font-semibold">Megjegyzés</span>
                <textarea class="field" rows="2" bind:value={form.note}></textarea>
                {#if form.errors.note}<span class="error">{form.errors.note}</span>{/if}
            </label>
        {:else}
            <div class="flex flex-col items-start gap-2 rounded border border-stone-200 bg-white px-4 py-3">
                <p class="text-sm text-stone-600">
                    A válasz, a forrás és a megjegyzés rejtve van. Ha nem feded fel őket, mentéskor nem változnak.
                </p>
                <button class="button-secondary" type="button" onclick={reveal}>Felfedés és szerkesztés</button>
                {#if revealFailed}<p class="error">A válasz betöltése nem sikerült. Próbáld újra.</p>{/if}
            </div>
        {/if}
        <div class="flex flex-col gap-1">
            <label class="font-semibold" for="tags">Címkék</label>
            <TagInput bind:value={form.tags} suggestions={tags} />
            {#if form.errors.tags}<span class="error">{form.errors.tags}</span>{/if}
        </div>
        <label class="flex flex-col gap-1">
            <span class="font-semibold">Állapot</span>
            <select class="field" bind:value={form.status}>
                {#each statuses as status (status)}
                    <option value={status}>{statusLabels[status]}</option>
                {/each}
            </select>
            <span class="text-sm text-stone-600">
                Ha a kérdés vagy a válasz változik, az állapot újra „Ellenőrizetlen” lesz.
            </span>
        </label>
        {#if form.errors.duplicates}
            <DuplicateWarning messages={form.errors.duplicates} bind:accepted={form.accept_duplicates} />
        {/if}
        <div class="flex items-center gap-4">
            <button class="button" disabled={form.processing}>Mentés</button>
            <Link class="link" href="/cards">Mégse</Link>
        </div>
    </form>
</AppLayout>
