<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';

import { Button } from '@/components/ui/button';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import AuthLayout from '@/layouts/AuthLayout.vue';
</script>

<template>
    <AuthLayout title="Create an account" description="Enter your details to get started">
        <Form
            v-slot="{ errors, processing }"
            action="/register"
            method="post"
            :reset-on-error="['password', 'password_confirmation']"
        >
            <FieldGroup>
                <Field :data-invalid="errors.name ? true : undefined">
                    <FieldLabel for="name">Name</FieldLabel>
                    <Input
                        id="name"
                        name="name"
                        autocomplete="name"
                        required
                        autofocus
                        :aria-invalid="errors.name ? true : undefined"
                    />
                    <FieldError :errors="[errors.name]" />
                </Field>

                <Field :data-invalid="errors.email ? true : undefined">
                    <FieldLabel for="email">Email</FieldLabel>
                    <Input
                        id="email"
                        name="email"
                        type="email"
                        placeholder="m@example.com"
                        autocomplete="username"
                        required
                        :aria-invalid="errors.email ? true : undefined"
                    />
                    <FieldError :errors="[errors.email]" />
                </Field>

                <Field :data-invalid="errors.password ? true : undefined">
                    <FieldLabel for="password">Password</FieldLabel>
                    <Input
                        id="password"
                        name="password"
                        type="password"
                        autocomplete="new-password"
                        required
                        :aria-invalid="errors.password ? true : undefined"
                    />
                    <FieldError :errors="[errors.password]" />
                </Field>

                <Field :data-invalid="errors.password_confirmation ? true : undefined">
                    <FieldLabel for="password_confirmation">Confirm password</FieldLabel>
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
                        Create account
                    </Button>
                    <FieldDescription class="text-center">
                        Already have an account?
                        <Link href="/login">Log in</Link>
                    </FieldDescription>
                </Field>
            </FieldGroup>
        </Form>
    </AuthLayout>
</template>
