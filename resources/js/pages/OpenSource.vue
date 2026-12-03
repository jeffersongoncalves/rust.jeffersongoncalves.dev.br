<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import Layout from '../components/Layout.vue';
import ProjectCard from '../components/ProjectCard.vue';
import { useI18n } from '../i18n';
import type { Category, Project, SiteStats } from '../types';

const props = defineProps<{
    copy: Record<string, string> | null;
    sponsorsBody: string | null;
    stats: SiteStats | null;
    sponsorsUrl: string | null;
    top: Project[];
    categories: Category[];
}>();

const { url, number } = useI18n();

const levels = ['bg-ink-800', 'bg-amber-900', 'bg-amber-700', 'bg-amber-500', 'bg-amber-300'];

function label(key: string): string {
    return props.copy?.[key.replace(/^os\./, '')] ?? key;
}

function value(card: SiteStats['cards'][number]): string {
    const shown = card.decimals ? card.target.toFixed(card.decimals) : number(card.target);
    return shown + (card.suffix ?? '');
}
</script>

<template>
    <Layout>
        <h1 class="text-4xl text-ink-50 sm:text-5xl">
            {{ copy?.page_title }}<br />
            <span class="text-ink-400 italic">{{ copy?.page_title_2 }}</span>
        </h1>
        <p class="mt-4 max-w-2xl text-lg text-ink-300">{{ copy?.page_sub }}</p>

        <section v-if="stats?.cards?.length" class="mt-14 grid grid-cols-2 gap-4 lg:grid-cols-4">
            <div v-for="card in stats.cards" :key="card.label_key" class="rounded-xl border border-ink-800 bg-ink-900/50 p-5">
                <div class="font-display text-3xl text-ink-50">{{ value(card) }}</div>
                <div class="mt-1 text-sm text-ink-400">{{ label(card.label_key) }}</div>
            </div>
        </section>

        <section v-if="stats?.contributions?.cells?.length" class="mt-16">
            <h2 class="text-2xl text-ink-50">
                {{ copy?.contributions }}
                <span class="text-ink-400 italic">{{ number(stats.contributions.total) }} {{ copy?.contributions_2 }}</span>
            </h2>
            <div class="mt-6 overflow-x-auto">
                <div class="grid w-max grid-flow-col grid-rows-7 gap-[3px]" role="img" :aria-label="`${number(stats.contributions.total)} ${copy?.contributions_2}`">
                    <span v-for="(level, i) in stats.contributions.cells" :key="i" :class="levels[level] ?? levels[0]" class="size-2.5 rounded-[2px]" />
                </div>
            </div>
        </section>

        <section v-if="top.length" class="mt-16">
            <h2 class="text-2xl text-ink-50">{{ copy?.top_repos }}</h2>
            <div class="mt-6 grid gap-4 md:grid-cols-2">
                <ProjectCard v-for="project in top" :key="project.id" :project :categories />
            </div>
            <div v-if="stats" class="mt-8 text-center">
                <Link :href="url('/projects')" class="font-mono text-sm text-ink-200 hover:text-amber-400">
                    {{ copy?.view_all_repos?.replace(':count', String(stats.repos)) }}
                </Link>
            </div>
        </section>

        <section class="mt-16 grid items-end gap-8 border-t border-ink-800 pt-12 lg:grid-cols-12">
            <div class="lg:col-span-7">
                <h2 class="text-2xl text-ink-50">
                    {{ copy?.sponsors_count }}
                    <template v-if="stats?.public_sponsors">
                        <br /><span class="text-ink-400 italic">{{ copy?.sponsors_count_2 }}</span>
                    </template>
                </h2>
                <p class="mt-4 text-ink-300">{{ sponsorsBody }}</p>
            </div>
            <div class="flex flex-wrap gap-3 lg:col-span-5 lg:justify-end">
                <Link :href="url('/sponsors')" class="rounded-lg bg-amber-500 px-5 py-2.5 font-medium text-ink-950 hover:bg-amber-400">
                    {{ copy?.view_tiers }}
                </Link>
                <a
                    v-if="sponsorsUrl"
                    :href="sponsorsUrl"
                    target="_blank"
                    rel="noopener"
                    class="rounded-lg border border-ink-800 px-5 py-2.5 text-ink-200 hover:border-amber-500/50"
                >
                    GitHub Sponsors ↗
                </a>
            </div>
        </section>
    </Layout>
</template>
