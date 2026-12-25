<script lang="ts">
    let { prompt }: { prompt: string } = $props();

    let field: HTMLTextAreaElement;
    let result = $state<'copied' | 'failed' | null>(null);

    // A changed prompt has not been copied yet.
    $effect(() => {
        void prompt;
        result = null;
    });

    async function copy() {
        try {
            await navigator.clipboard.writeText(prompt);
            result = 'copied';
        } catch {
            field.select();
            result = 'failed';
        }
    }
</script>

<div class="flex flex-col gap-2">
    <div class="flex items-center gap-4">
        <button class="button" type="button" onclick={copy}>Prompt másolása</button>
        <span role="status">
            {#if result === 'copied'}Kimásolva.{/if}
            {#if result === 'failed'}Nem sikerült a másolás. Kijelöltem a szöveget, másold ki kézzel.{/if}
        </span>
    </div>
    <textarea
        class="field font-mono text-sm"
        rows="16"
        readonly
        aria-label="Prompt"
        bind:this={field}
        value={prompt}
    ></textarea>
</div>
