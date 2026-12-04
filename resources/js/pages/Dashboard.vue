<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { GalleryVerticalEnd } from '@lucide/vue';

import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';

const page = usePage();
</script>

<template>
    <div class="flex min-h-svh flex-col bg-muted">
        <header class="flex items-center gap-4 border-b bg-background px-6 py-3">
            <Link href="/" class="flex items-center gap-2 font-medium">
                <div class="flex size-6 items-center justify-center rounded-md bg-primary text-primary-foreground">
                    <GalleryVerticalEnd class="size-4" />
                </div>
                {{ page.props.name }}
            </Link>
            <span class="ml-auto text-sm text-muted-foreground">{{ page.props.auth.user?.email }}</span>
            <Button variant="outline" size="sm" as-child>
                <Link href="/logout" method="post" as="button">Log out</Link>
            </Button>
        </header>

        <main class="mx-auto flex w-full max-w-4xl flex-col gap-6 p-6 md:p-10">
            <Alert v-if="page.props.status">
                <AlertDescription>{{ page.props.status }}</AlertDescription>
            </Alert>

            <Card>
                <CardHeader>
                    <CardTitle>Welcome, {{ page.props.auth.user?.name }}</CardTitle>
                    <CardDescription>You're logged in.</CardDescription>
                </CardHeader>
            </Card>
        </main>
    </div>
</template>
