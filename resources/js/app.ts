import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/svelte';

void createInertiaApp({
    progress: {
        color: '#b45309',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
