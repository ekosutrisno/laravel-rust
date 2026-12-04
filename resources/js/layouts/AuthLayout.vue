<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { GalleryVerticalEnd } from '@lucide/vue';

import { Alert, AlertDescription } from '@/components/ui/alert';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';

defineProps<{
    title: string;
    description?: string;
}>();

const page = usePage();
</script>

<template>
    <div class="flex min-h-svh flex-col items-center justify-center gap-6 bg-muted p-6 md:p-10">
        <div class="flex w-full max-w-sm flex-col gap-6">
            <Link href="/" class="flex items-center gap-2 self-center font-medium">
                <div class="flex size-6 items-center justify-center rounded-md bg-primary text-primary-foreground">
                    <GalleryVerticalEnd class="size-4" />
                </div>
                {{ page.props.name }}
            </Link>

            <Card>
                <CardHeader class="text-center">
                    <CardTitle class="text-xl">{{ title }}</CardTitle>
                    <CardDescription v-if="description">{{ description }}</CardDescription>
                </CardHeader>
                <CardContent class="flex flex-col gap-6">
                    <Alert v-if="page.props.status">
                        <AlertDescription>{{ page.props.status }}</AlertDescription>
                    </Alert>

                    <slot />
                </CardContent>
            </Card>
        </div>
    </div>
</template>
