<script lang="ts">
    import { Link, useForm } from '@inertiajs/svelte';
    import DuplicateWarning from '../../components/DuplicateWarning.svelte';
    import TagInput from '../../components/TagInput.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import { statuses, statusLabels, type CardStatus, type Tag } from '../../types';

    let { tags }: { tags: Tag[] } = $props();

    const form = useForm({
        question: '',
        answer: '',
        tags: [] as string[],
        source_url: '',
        note: '',
        status: 'unchecked' as CardStatus,
        accept_duplicates: false,
        duplicates: '',
    });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/cards');
    }
</script>

<AppLayout title="Új kártya">
    <form class="flex max-w-2xl flex-col gap-4" onsubmit={submit}>
        <label class="flex flex-col gap-1">
            <span class="font-semibold">Kérdés</span>
            <textarea class="field" rows="3" bind:value={form.question}></textarea>
            {#if form.errors.question}<span class="error">{form.errors.question}</span>{/if}
        </label>
        <label class="flex flex-col gap-1">
            <span class="font-semibold">Válasz</span>
            <input class="field" autocomplete="off" bind:value={form.answer} />
            {#if form.errors.answer}<span class="error">{form.errors.answer}</span>{/if}
        </label>
        <div class="flex flex-col gap-1">
            <label class="font-semibold" for="tags">Címkék</label>
            <TagInput bind:value={form.tags} suggestions={tags} />
            {#if form.errors.tags}<span class="error">{form.errors.tags}</span>{/if}
        </div>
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
        <label class="flex flex-col gap-1">
            <span class="font-semibold">Állapot</span>
            <select class="field" bind:value={form.status}>
                {#each statuses as status (status)}
                    <option value={status}>{statusLabels[status]}</option>
                {/each}
            </select>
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
