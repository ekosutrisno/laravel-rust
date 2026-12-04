<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';

import Terrain from '@/components/Terrain.vue';
import { Button } from '@/components/ui/button';

import laravel from '../../images/laravel.svg';

defineProps<{
    laravelVersion: string;
}>();

const docs = 'https://laravel.com/rust/docs';

const page = usePage();
</script>

<template>
    <div
        class="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-white text-[#706f6c]"
    >
        <Terrain />

        <nav class="absolute top-6 right-6 flex items-center gap-2">
            <Button v-if="page.props.auth.user" variant="outline" size="sm" as-child>
                <Link href="/dashboard">Dashboard</Link>
            </Button>
            <template v-else>
                <Button variant="ghost" size="sm" as-child>
                    <Link href="/login">Log in</Link>
                </Button>
                <Button variant="outline" size="sm" as-child>
                    <Link href="/register">Register</Link>
                </Button>
            </template>
        </nav>

        <footer class="absolute inset-x-0 bottom-6 flex items-center justify-center gap-4">
            <img
                :src="laravel"
                alt="Laravel"
                :title="`Laravel for Rust v${laravelVersion}`"
                class="h-6 w-auto opacity-65"
            />
            <a
                :href="docs"
                target="_blank"
                class="font-medium text-zinc-400 underline decoration-zinc-500/30 underline-offset-4 transition hover:decoration-zinc-500 text-[11px]"
            >
                Documentation
            </a>
        </footer>
    </div>
</template>
