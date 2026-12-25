<script lang="ts">
    import PrinterForm from '../../components/PrinterForm.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import type { Paper } from '../../types';

    let { papers }: { papers: Paper[] } = $props();
</script>

<AppLayout title="Új nyomtató">
    <PrinterForm {papers} />
</AppLayout>
