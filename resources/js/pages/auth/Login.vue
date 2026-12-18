<script setup lang="ts">
import { KeyRound } from '@lucide/vue';

import { Button } from '@/components/ui/button';
import AuthLayout from '@/layouts/AuthLayout.vue';

defineProps<{
    keycloak: boolean;
}>();
</script>

<template>
    <AuthLayout title="Welcome back" description="Log in with your Keycloak account">
        <!-- A full page visit, because the browser has to leave the app for Keycloak. -->
        <Button v-if="keycloak" class="w-full" as-child>
            <a href="/auth/keycloak/redirect">
                <KeyRound />
                Continue with Keycloak
            </a>
        </Button>

        <p v-else class="text-center text-sm text-muted-foreground">
            Single sign-on isn't set up yet, so logging in is unavailable.
        </p>
    </AuthLayout>
</template>
