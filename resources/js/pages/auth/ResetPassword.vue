<script setup lang="ts">
import { Form } from '@inertiajs/vue3';

import { Button } from '@/components/ui/button';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import AuthLayout from '@/layouts/AuthLayout.vue';

defineProps<{
    token: string;
    email: string;
}>();
</script>

<template>
    <AuthLayout title="Reset your password" description="Choose a new password for your account">
        <Form
            v-slot="{ errors, processing }"
            action="/reset-password"
            method="post"
            :reset-on-error="['password', 'password_confirmation']"
        >
            <input type="hidden" name="token" :value="token" />

            <FieldGroup>
                <Field :data-invalid="errors.email ? true : undefined">
                    <FieldLabel for="email">Email</FieldLabel>
                    <Input
                        id="email"
                        name="email"
                        type="email"
                        autocomplete="username"
                        readonly
                        :default-value="email"
                        :aria-invalid="errors.email ? true : undefined"
                    />
                    <FieldError :errors="[errors.email]" />
                </Field>

                <Field :data-invalid="errors.password ? true : undefined">
                    <FieldLabel for="password">New password</FieldLabel>
                    <Input
                        id="password"
                        name="password"
                        type="password"
                        autocomplete="new-password"
                        required
                        autofocus
                        :aria-invalid="errors.password ? true : undefined"
                    />
                    <FieldError :errors="[errors.password]" />
                </Field>

                <Field :data-invalid="errors.password_confirmation ? true : undefined">
                    <FieldLabel for="password_confirmation">Confirm new password</FieldLabel>
                    <Input
                        id="password_confirmation"
                        name="password_confirmation"
                        type="password"
                        autocomplete="new-password"
                        required
                        :aria-invalid="errors.password_confirmation ? true : undefined"
                    />
                    <FieldError :errors="[errors.password_confirmation]" />
                </Field>

                <Field>
                    <Button type="submit" :disabled="processing">
                        <Spinner v-if="processing" />
                        Reset password
                    </Button>
                </Field>
            </FieldGroup>
        </Form>
    </AuthLayout>
</template>
