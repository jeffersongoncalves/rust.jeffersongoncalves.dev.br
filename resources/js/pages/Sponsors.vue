<script setup lang="ts">
import Layout from '../components/Layout.vue';

type Copy = Record<'title_1' | 'title_2' | 'sub' | 'count' | 'github_sponsors' | 'github_sub' | 'buymeacoffee' | 'buymeacoffee_sub' | 'patreon' | 'patreon_sub', string>;

const props = defineProps<{ copy: Partial<Copy> | null; sponsors: number | null; social: Record<string, string> | null }>();

const channels = [
    { key: 'sponsors', title: 'github_sponsors', sub: 'github_sub' },
    { key: 'buymeacoffee', title: 'buymeacoffee', sub: 'buymeacoffee_sub' },
    { key: 'patreon', title: 'patreon', sub: 'patreon_sub' },
] as const;
</script>

<template>
    <Layout>
        <h1 class="text-4xl text-ink-50 sm:text-5xl">
            {{ copy?.title_1 }}<br />
            <span class="text-ink-400 italic">{{ copy?.title_2 }}</span>
        </h1>
        <p class="mt-4 max-w-2xl text-lg text-ink-300">{{ copy?.sub }}</p>
        <p v-if="props.sponsors" class="mt-4 font-mono text-sm text-amber-400">{{ copy?.count }}</p>

        <div class="mt-12 flex flex-col gap-4">
            <template v-for="channel in channels" :key="channel.key">
                <a
                    v-if="social?.[channel.key]"
                    :href="social[channel.key]"
                    target="_blank"
                    rel="noopener"
                    class="flex items-center justify-between rounded-xl border border-ink-800 bg-ink-900/50 p-6 transition hover:border-amber-500/40"
                >
                    <div>
                        <div class="font-display text-xl text-ink-100">{{ copy?.[channel.title] }}</div>
                        <div class="mt-1 font-mono text-xs text-ink-400">{{ copy?.[channel.sub] }}</div>
                    </div>
                    <span class="font-mono text-ink-400">→</span>
                </a>
            </template>
        </div>
    </Layout>
</template>
