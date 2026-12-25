<script lang="ts">
    import { revealAnswer } from '../answers';
    import type { RevealedAnswer } from '../types';

    let { cardId }: { cardId: string } = $props();

    let revealed = $state<RevealedAnswer | null>(null);
    let failed = $state(false);

    async function reveal() {
        failed = false;

        try {
            revealed = await revealAnswer(cardId);
        } catch {
            failed = true;
        }
    }
</script>

{#if revealed}
    <div class="flex flex-col gap-1 rounded bg-stone-100 px-3 py-2 text-sm">
        <p><span class="font-semibold">Válasz:</span> {revealed.answer}</p>
        {#if revealed.note}
            <p class="whitespace-pre-line"><span class="font-semibold">Megjegyzés:</span> {revealed.note}</p>
        {/if}
        {#if revealed.source_url}
            <a class="link break-all" href={revealed.source_url} target="_blank" rel="noopener noreferrer">
                {revealed.source_url}
            </a>
        {/if}
        <button class="link self-start" type="button" onclick={() => (revealed = null)}>Elrejtés</button>
    </div>
{:else}
    <button class="link self-start text-sm" type="button" onclick={reveal}>Válasz mutatása</button>
    {#if failed}
        <p class="error">A válasz betöltése nem sikerült. Próbáld újra.</p>
    {/if}
{/if}
