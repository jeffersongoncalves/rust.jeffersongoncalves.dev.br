<script setup lang="ts">
import Layout from '../components/Layout.vue';

defineProps<{ copy: Record<string, string> | null; social: Record<string, string> | null }>();

const networks = [
    ['linkedin', 'LinkedIn'],
    ['mastodon', 'Mastodon'],
    ['x', 'X'],
] as const;
</script>

<template>
    <Layout>
        <h1 class="text-4xl text-ink-50 sm:text-5xl">{{ copy?.title }}</h1>
        <p class="mt-4 max-w-2xl text-lg text-ink-300">{{ copy?.sub }}</p>

        <div class="mt-12 grid gap-4 md:grid-cols-2">
            <div class="flex flex-col gap-3 rounded-xl border border-ink-800 bg-ink-900/50 p-6">
                <h2 class="text-xl text-ink-100">{{ copy?.email_title }}</h2>
                <p class="text-sm text-ink-300">{{ copy?.email_body }}</p>
                <a v-if="social?.email" :href="`mailto:${social.email}`" class="self-start rounded-lg bg-amber-500 px-4 py-2 text-sm font-medium text-ink-950 hover:bg-amber-400">
                    {{ social.email }}
                </a>
            </div>
            <div class="flex flex-col gap-3 rounded-xl border border-ink-800 bg-ink-900/50 p-6">
                <h2 class="text-xl text-ink-100">{{ copy?.issues_title }}</h2>
                <p class="text-sm text-ink-300">{{ copy?.issues_body }}</p>
                <a v-if="social?.github" :href="social.github" target="_blank" rel="noopener" class="self-start rounded-lg border border-ink-700 px-4 py-2 text-sm text-ink-100 hover:border-amber-500/40">
                    GitHub ↗
                </a>
            </div>
            <div class="flex flex-col gap-3 rounded-xl border border-ink-800 bg-ink-900/50 p-6 md:col-span-2">
                <h2 class="text-xl text-ink-100">{{ copy?.social_title }}</h2>
                <p class="text-sm text-ink-300">{{ copy?.social_body }}</p>
                <p class="flex flex-wrap gap-3">
                    <template v-for="[key, label] in networks" :key="key">
                        <a v-if="social?.[key]" :href="social[key]" target="_blank" rel="noopener" class="rounded-lg border border-ink-700 px-4 py-2 text-sm text-ink-100 hover:border-amber-500/40">
                            {{ label }} ↗
                        </a>
                    </template>
                </p>
            </div>
        </div>
    </Layout>
</template>
