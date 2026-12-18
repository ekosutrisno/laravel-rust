<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import { KeyRound } from '@lucide/vue';

import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldSeparator } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import AuthLayout from '@/layouts/AuthLayout.vue';

defineProps<{
    keycloak: boolean;
}>();
</script>

<template>
    <AuthLayout title="Welcome back" description="Log in with your email and password">
        <template v-if="keycloak">
            <!-- A full page visit, because the browser has to leave the app for Keycloak. -->
            <Button variant="outline" as-child>
                <a href="/auth/keycloak/redirect">
                    <KeyRound />
                    Continue with Keycloak
                </a>
            </Button>

            <FieldSeparator class="*:data-[slot=field-separator-content]:bg-card">
                Or continue with email
            </FieldSeparator>
        </template>

        <Form v-slot="{ errors, processing }" action="/login" method="post" :reset-on-error="['password']">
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

                <Field :data-invalid="errors.password ? true : undefined">
                    <div class="flex items-center">
                        <FieldLabel for="password">Password</FieldLabel>
                        <Link href="/forgot-password" class="ml-auto text-sm underline-offset-4 hover:underline">
                            Forgot your password?
                        </Link>
                    </div>
                    <Input
                        id="password"
                        name="password"
                        type="password"
                        autocomplete="current-password"
                        required
                        :aria-invalid="errors.password ? true : undefined"
                    />
                    <FieldError :errors="[errors.password]" />
                </Field>

                <Field orientation="horizontal">
                    <Checkbox id="remember" name="remember" />
                    <FieldLabel for="remember" class="font-normal">Remember me</FieldLabel>
                </Field>

                <Field>
                    <Button type="submit" :disabled="processing">
                        <Spinner v-if="processing" />
                        Log in
                    </Button>
                    <FieldDescription class="text-center">
                        Don't have an account?
                        <Link href="/register">Sign up</Link>
                    </FieldDescription>
                </Field>
            </FieldGroup>
        </Form>
    </AuthLayout>
</template>
