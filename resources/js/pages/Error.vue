<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import Layout from '../components/Layout.vue';
import { useI18n } from '../i18n';

defineProps<{ error: { status: number; message: string } }>();

const { t, url } = useI18n();
</script>

<template>
    <Layout>
        <div class="py-24 text-center">
            <p class="font-mono text-6xl font-bold text-amber-400">{{ error.status }}</p>
            <h1 class="mt-4 text-2xl font-semibold text-zinc-100">
                {{ error.status === 404 ? t('notFound') : t('errorTitle') }}
            </h1>
            <Link :href="url()" class="mt-8 inline-block text-amber-400 hover:underline">← {{ t('home') }}</Link>
        </div>
    </Layout>
</template>
