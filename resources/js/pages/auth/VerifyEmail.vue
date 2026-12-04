<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';

import { Button } from '@/components/ui/button';
import { Field, FieldDescription } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';
import AuthLayout from '@/layouts/AuthLayout.vue';

defineProps<{
    email: string;
}>();
</script>

<template>
    <AuthLayout title="Verify your email" :description="`We've sent a verification link to ${email}`">
        <Form v-slot="{ processing }" action="/verify-email" method="post">
            <Field>
                <Button type="submit" :disabled="processing">
                    <Spinner v-if="processing" />
                    Resend verification email
                </Button>
                <FieldDescription class="text-center">
                    Wrong account?
                    <Link href="/logout" method="post" as="button">Log out</Link>
                </FieldDescription>
            </Field>
        </Form>
    </AuthLayout>
</template>
