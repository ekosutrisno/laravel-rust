export interface User {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    provider: string | null;
    created_at: string;
    updated_at: string;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            auth: { user: User | null };
            status: string | null;
        };
    }
}
