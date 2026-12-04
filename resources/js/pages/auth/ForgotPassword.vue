<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';

import { Button } from '@/components/ui/button';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import AuthLayout from '@/layouts/AuthLayout.vue';
</script>

<template>
    <AuthLayout title="Forgot your password?" description="Enter your email and we'll send you a reset link">
        <Form v-slot="{ errors, processing }" action="/forgot-password" method="post">
            <FieldGroup>
                <Field :data-invalid="errors.email ? true : undefined">
                    <FieldLabel for="email">Email</FieldLabel>
                    <Input
                        id="email"
                        name="email"
                        type="email"
                        placeholder="m@example.com"
                        autocomplete="username"
                        required
                        autofocus
                        :aria-invalid="errors.email ? true : undefined"
                    />
                    <FieldError :errors="[errors.email]" />
                </Field>

                <Field>
                    <Button type="submit" :disabled="processing">
                        <Spinner v-if="processing" />
                        Email reset link
                    </Button>
                    <FieldDescription class="text-center">
                        Remembered it?
                        <Link href="/login">Back to log in</Link>
                    </FieldDescription>
                </Field>
            </FieldGroup>
        </Form>
    </AuthLayout>
</template>
