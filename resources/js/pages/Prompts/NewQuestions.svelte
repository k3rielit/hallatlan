<script lang="ts">
    import { Link, router } from '@inertiajs/svelte';
    import { untrack } from 'svelte';
    import CopyPrompt from '../../components/CopyPrompt.svelte';
    import PromptTabs from '../../components/PromptTabs.svelte';
    import TagInput from '../../components/TagInput.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import type { Tag } from '../../types';

    interface Props {
        prompt: string;
        count: number;
        audience: 'family' | 'adult';
        chosen_tags: string[];
        listed: number;
        total: number;
        tags: Tag[];
    }

    let props: Props = $props();

    let count = $state<number | null>(untrack(() => props.count));
    let audience = $state(untrack(() => props.audience));
    let chosenTags = $state(untrack(() => props.chosen_tags));

    let isValidCount = $derived(count !== null && Number.isInteger(count) && count >= 1 && count <= 100);
    let isFirstRun = true;

    $effect(() => {
        const query = { count, audience, tags: $state.snapshot(chosenTags) };

        if (isFirstRun) {
            isFirstRun = false;
            return;
        }

        if (!isValidCount) {
            return;
        }

        const timer = setTimeout(
            () =>
                router.get('/prompts/new-questions', query, {
                    preserveState: true,
                    preserveScroll: true,
                    replace: true,
                }),
            300,
        );

        return () => clearTimeout(timer);
    });
</script>

<AppLayout title="AI-prompt">
    <PromptTabs />
    <div class="flex max-w-2xl flex-col gap-4">
        <label class="flex flex-col gap-1">
            <span class="font-semibold">Hány kérdést kérsz?</span>
            <input class="field" type="number" min="1" max="100" bind:value={count} />
            {#if !isValidCount}<span class="error">Adj meg egy számot 1 és 100 között.</span>{/if}
        </label>
        <div class="flex flex-col gap-1">
            <label class="font-semibold" for="tags">Témák</label>
            <TagInput bind:value={chosenTags} suggestions={props.tags} />
        </div>
        <label class="flex flex-col gap-1">
            <span class="font-semibold">Közönség</span>
            <select class="field" bind:value={audience}>
                <option value="family">Családi</option>
                <option value="adult">Felnőtt</option>
            </select>
        </label>
        <p class="text-sm text-stone-600">
            {#if props.listed < props.total}
                A prompt a {props.total} meglévő kérdésből {props.listed} darabot sorol fel, elöl a választott témákkal,
                utána a legújabbakkal. A többit az AI megismételheti, de az importálás kiszűri az azonosakat.
            {:else}
                A promptban mind a {props.total} meglévő kérdésed szerepel, válaszok nélkül.
            {/if}
        </p>
        <CopyPrompt prompt={props.prompt} />
        <ol class="flex list-decimal flex-col gap-1 pl-5 text-stone-700">
            <li>Illeszd be a promptot egy olyan AI-chatbe, amelyik tud a weben keresni.</li>
            <li>
                Ha te is játszani fogsz, kérd a CSV-t letölthető fájlként, és ne nézz bele: benne vannak a válaszok.
            </li>
            <li>Töltsd fel a kapott CSV-t az <Link class="link" href="/imports/create">Importálás</Link> oldalon.</li>
        </ol>
    </div>
</AppLayout>
