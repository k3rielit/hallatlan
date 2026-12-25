<script lang="ts">
    import PrinterForm from '../../components/PrinterForm.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import type { Paper, Printer } from '../../types';

    let { papers, printer }: { papers: Paper[]; printer: Printer } = $props();
</script>

<AppLayout title="Nyomtató szerkesztése">
    <PrinterForm {papers} {printer} />
</AppLayout>
